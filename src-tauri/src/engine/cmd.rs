use std::os::windows::process::CommandExt;
use std::process::Command;

pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Creates a std::process::Command configured with CREATE_NO_WINDOW so
/// helper tools (powercfg, powershell, netsh) never flash a console over a game.
pub fn hidden_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}
