use greetd_ipc::codec::SyncCodec;
use greetd_ipc::{AuthMessageType, ErrorType, Request, Response};
use std::env;
use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::net::UnixStream;
use std::process::Command;

fn log_debug(content: &str) {
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open("/tmp/login-debug.log") 
    {
        let _ = writeln!(file, "{}", content);
    }
}

pub fn authenticate_and_start(username: &str, password: &str, session_cmd: &[String]) -> Result<(), String> {
    let sock_path = env::var("GREETD_SOCK")
        .map_err(|_| "GREETD_SOCK environment variable is not set".to_string())?;
    
    log_debug(&format!("Attempting login for username: {}", username));
    log_debug(&format!("GREETD_SOCK: {}", sock_path));
    log_debug(&format!("Session command: {:?}", session_cmd));
    log_debug(&format!("Password length: {}", password.len()));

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
                    log_debug(&format!("Auth error message received: {}", auth_message));
                    return Err(auth_message);
                }
            }
            Response::Success => {
                log_debug("Authentication successful! Starting session...");
                let env = vec![
                    format!("HOME=/home/{}", username),
                    format!("USER={}", username),
                    format!("WAYFIRE_CONFIG_FILE=/home/{}/.config/wayfire/wayfire.ini", username),
                    "XDG_SESSION_TYPE=wayland".to_string(),
                    "XDG_CURRENT_DESKTOP=wayfire".to_string(),
                    "PATH=/usr/local/bin:/usr/bin:/bin:/usr/local/sbin:/usr/sbin".to_string(),
                ];
                
                let session_cmd = vec![
                    "wayfire".to_string(),
                    "-d".to_string(),
                ];
                
                Request::StartSession {
                    cmd: session_cmd,
                    env,
                }
                .write_to(&mut stream)
                .map_err(|e| format!("Failed to send StartSession: {e}"))?;
                
                match Response::read_from(&mut stream) {
                    Ok(Response::Success) => {
                        log_debug("Session started successfully.");
                        return Ok(());
                    }
                    Ok(Response::Error { description, .. }) => {
                        log_debug(&format!("Error starting session: {}", description));
                        return Err(description);
                    }
                    Ok(_) => {
                        log_debug("Unexpected response starting session");
                        return Err("Unexpected response starting session".to_string());
                    }
                    Err(e) => {
                        log_debug(&format!("Socket error starting session: {e}"));
                        return Err(format!("Socket error starting session: {e}"));
                    }
                }
            }
            Response::Error {
                error_type,
                description,
            } => {
                let _ = cancel_session(&mut stream);
                log_debug(&format!("Response error: {:?} - {}", error_type, description));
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
    log_debug(&format!("Executing power action: {}", action));
    let _ = Command::new("loginctl").arg(action).spawn();
}