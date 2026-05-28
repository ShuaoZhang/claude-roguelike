use std::env;
use std::process::Command;

#[derive(Debug, Clone, PartialEq)]
pub enum TerminalEnv {
    Tmux,
    Kitty,
    ITerm2,
    WezTerm,
    VsCode,
    Zellij,
    Unknown,
}

impl TerminalEnv {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Tmux => "tmux",
            Self::Kitty => "kitty",
            Self::ITerm2 => "iTerm2",
            Self::WezTerm => "WezTerm",
            Self::VsCode => "VS Code",
            Self::Zellij => "Zellij",
            Self::Unknown => "unknown",
        }
    }
}

pub fn detect() -> TerminalEnv {
    if env::var("TMUX").is_ok() {
        return TerminalEnv::Tmux;
    }
    if env::var("ZELLIJ").is_ok() {
        return TerminalEnv::Zellij;
    }
    if let Ok(term) = env::var("TERM") {
        if term == "xterm-kitty" {
            return TerminalEnv::Kitty;
        }
    }
    if let Ok(prog) = env::var("TERM_PROGRAM") {
        match prog.as_str() {
            "iTerm.app" => return TerminalEnv::ITerm2,
            "WezTerm" => return TerminalEnv::WezTerm,
            "vscode" => return TerminalEnv::VsCode,
            _ => {}
        }
    }
    TerminalEnv::Unknown
}

pub fn open_side_pane(env: &TerminalEnv, play_cmd: &str) -> Result<(), Box<dyn std::error::Error>> {
    match env {
        TerminalEnv::Tmux => {
            Command::new("tmux")
                .args(["split-window", "-h", "-l", "30", play_cmd])
                .spawn()?;
        }
        TerminalEnv::Kitty => {
            Command::new("kitten")
                .args(["@", "launch", "--location=vsplit", "--cwd=current", play_cmd])
                .spawn()?;
        }
        TerminalEnv::WezTerm => {
            Command::new("wezterm")
                .args(["cli", "split-pane", "--right", "--percent", "20", "--", play_cmd])
                .spawn()?;
        }
        TerminalEnv::Zellij => {
            Command::new("zellij")
                .args(["run", "--direction", "right", "--", play_cmd])
                .spawn()?;
        }
        TerminalEnv::ITerm2 => {
            let script = format!(
                r#"tell application "iTerm2"
                    tell current session of current window
                        set newSession to (split vertically with default profile)
                        tell newSession
                            write text "{}"
                        end tell
                    end tell
                end tell"#,
                play_cmd
            );
            Command::new("osascript").args(["-e", &script]).spawn()?;
        }
        TerminalEnv::VsCode | TerminalEnv::Unknown => {
            return Err("Cannot auto-open side pane in this terminal. Run 'claude-roguelike play' manually in a side pane.".into());
        }
    }
    Ok(())
}
