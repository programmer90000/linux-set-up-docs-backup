use greetd_ipc::codec::SyncCodec;
use greetd_ipc::{AuthMessageType, ErrorType, Request, Response};
use std::env;
use std::fs;
use std::os::unix::net::UnixStream;
use std::process::Command;

fn get_user_uid(username: &str) -> u32 {
    fs::read_to_string("/etc/passwd")
        .ok()
        .and_then(|content| {
            content.lines().find_map(|line| {
                let parts: Vec<&str> = line.split(':').collect();
                if parts.len() >= 3 && parts[0] == username {
                    parts[2].parse::<u32>().ok()
                } else {
                    None
                }
            })
        })
        .unwrap_or(1000)
}

pub fn authenticate_and_start(username: &str, password: &str, session_cmd: &[String]) -> Result<(), String> {
    let sock_path = env::var("GREETD_SOCK")
        .map_err(|_| "GREETD_SOCK environment variable is not set".to_string())?;
    
    let mut stream = UnixStream::connect(&sock_path)
        .map_err(|e| format!("Failed to connect to greetd socket: {e}"))?;
    
    Request::CreateSession {
        username: username.to_string(),
    }
    .write_to(&mut stream)
    .map_err(|e| format!("Failed to send CreateSession: {e}"))?;
    
    loop {
        let response = Response::read_from(&mut stream)
            .map_err(|e| format!("Failed to read greetd response: {e}"))?;
        
        match response {
            Response::AuthMessage {
                auth_message_type,
                auth_message,
            } => {
                let answer = match auth_message_type {
                    AuthMessageType::Secret => Some(password.to_string()),
                    AuthMessageType::Visible => Some(username.to_string()),
                    AuthMessageType::Info | AuthMessageType::Error => None,
                };
                
                Request::PostAuthMessageResponse { response: answer }
                    .write_to(&mut stream)
                    .map_err(|e| format!("Failed to send auth response: {e}"))?;

                if matches!(auth_message_type, AuthMessageType::Error) {
                    let _ = cancel_session(&mut stream);
                    return Err(auth_message);
                }
            }
            Response::Success => {
                let uid = get_user_uid(username);
                let runtime_dir = format!("/run/user/{}", uid);
                let _ = fs::create_dir_all(&runtime_dir);
                
                let env = vec![
                    format!("HOME=/home/{}", username),
                    format!("USER={}", username),
                    format!("UID={}", uid),
                    format!("XDG_RUNTIME_DIR=/run/user/{}", uid),
                    format!("WAYFIRE_CONFIG_FILE=/home/{}/.config/wayfire/wayfire.ini", username),
                    "XDG_SESSION_TYPE=wayland".to_string(),
                    "XDG_CURRENT_DESKTOP=wayfire".to_string(),
                    "XDG_SEAT=seat0".to_string(),
                    "XDG_VTNR=1".to_string(),
                    "PATH=/usr/local/bin:/usr/bin:/bin:/usr/local/sbin:/usr/sbin".to_string(),
                ];
                
                Request::StartSession {
                    cmd: session_cmd.to_vec(),
                    env,
                }
                .write_to(&mut stream)
                .map_err(|e| format!("Failed to send StartSession: {e}"))?;
                
                match Response::read_from(&mut stream) {
                    Ok(Response::Success) => {
                        return Ok(());
                    }
                    Ok(Response::Error { description, .. }) => {
                        return Err(description);
                    }
                    Ok(_) => {
                        return Err("Unexpected response starting session".to_string());
                    }
                    Err(e) => {
                        return Err(format!("Socket error starting session: {e}"));
                    }
                }
            }
            Response::Error {
                error_type,
                description,
            } => {
                let _ = cancel_session(&mut stream);
                return match error_type {
                    ErrorType::AuthError => Err("Authentication failed".to_string()),
                    ErrorType::Error => Err(description),
                };
            }
        }
    }
}

fn cancel_session(stream: &mut UnixStream) -> Result<(), ()> {
    Request::CancelSession.write_to(stream).map_err(|_| ())?;
    let _ = Response::read_from(stream);
    Ok(())
}

pub fn system_power_action(action: &str) {
    let _ = Command::new("loginctl").arg(action).spawn();
}
