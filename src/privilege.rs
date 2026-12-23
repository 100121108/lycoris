use std::process::Command;

pub fn requires_elevation() -> bool {
    cfg!(unix)
}

pub fn has_elevation() -> bool {
    if !requires_elevation() {
        return true;
    }

    Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|uid| uid.trim() == "0")
        .unwrap_or(false)
}
