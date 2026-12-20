Atone config file. Test if the keymaps are disabled correctly:
```
local M = {}
---@type AtoneConfig
M.opts = {
    layout = {
        direction = "left",
        scope = "tabpage",
        width = "adaptive",
    },
    diff_cur_node = {
        enabled = true,
        split_percent = 0.3,
        width = "adaptive",
        treesitter = true,
        inline_diff = true,
    },
    auto_attach = {
        enabled = true,
        excluded_ft = { "oil" },
    },
    marks = {
        persist = true,
        persist_path = vim.fn.stdpath("data") .. "/atone_marks.json",
        finders = { "fzf-lua", "telescope", "builtin" },
    },
     keymaps = {
--         tree = {
--             quit = { "<C-c>", "q" },
--             next_node = "j", -- support v:count
--             pre_node = "k", -- support v:count
--             jump_to_G = "G",
--             jump_to_gg = "gg",
--             undo_to = "<CR>",
--             set_mark = "m",
--             delete_mark = { "x", "X" },
--             delete_all_marks = "dM",
--             goto_mark = { "'", "`" },
--             mark_picker = "s",
--             help = { "?", "g?" },
--             undo = "u",
--             redo = "<C-r>",
--             set_sticky_ref = "=",
--             float_diff = "gd",
--         },
--         auto_diff = {
--             quit = { "<C-c>", "q" },
--             help = { "?", "g?" },
--             undo = "u",
--             redo = "<C-r>",
--             float_diff = "gd",
--         },
--         help = {
--             quit_help = { "<C-c>", "q" },
--         },
     },
     diff_float = {
        width = 0.8,
        height = 0.8,
        --- close the centred diff float when it loses focus.
        autoclose = true,
    },
    ui = {
        border = "single",
        compact = true,
        branch_symbols = "auto",
        node_label = {
            custom = false,
            formatter = function(ctx)
                return string.format(
                    "[%d] %s %s%s",
                    ctx.seq,
                    ctx.h_time,
                    ctx.bookmark or "",
                    ctx.is_sticky_ref and " [=]" or ""
                )
            end,
            extmark_opts = { strict = false },
        },
    },
}

local symbol_sets = {
    default = {
        node = "●",
        vline = "│",
        hline = "─",
        fork = "├",
        merge = "┴",
        corner = "╯",
    },
    branch = {
        node = "",
        vline = "",
        hline = "",
        fork = "",
        merge = "",
        corner = "",
        node_glyphs = {
            [0] = "", -- no connections
            [1] = "", -- up
            [2] = "", -- down
            [3] = "", -- up + down
            [4] = "", -- left
            [5] = "", -- up + left
            [6] = "", -- down + left
            [7] = "", -- up + down + left
            [8] = "", -- right
            [9] = "", -- up + right
            [10] = "", -- down + right
            [11] = "", -- up + down + right
            [12] = "", -- left + right
            [13] = "", -- up + left + right
            [14] = "", -- down + left + right
            [15] = "", -- up + down + left + right
        },
    },
}

function M.get_graph_symbols()
    local branch = M.opts.ui.branch_symbols
    if branch == "auto" then
        local term = vim.env.TERM or ""
        local term_program = vim.env.TERM_PROGRAM or ""
        branch = vim.env.KITTY_PID ~= nil
            or vim.env.WEZTERM_PANE ~= nil
            or term_program == "WezTerm"
            or term_program == "ghostty"
            or vim.env.GHOSTTY_RESOURCES_DIR ~= nil
            or term:find("kitty", 1, true) ~= nil
            or term:find("ghostty", 1, true) ~= nil
            or term:find("wezterm", 1, true) ~= nil
    end
    return branch and symbol_sets.branch or symbol_sets.default
end

function M.merge_config(user_opts)
    user_opts = user_opts or {}
    M.opts = vim.tbl_deep_extend("force", M.opts, user_opts)
end

return M
```