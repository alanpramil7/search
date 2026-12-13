use copypasta::{ClipboardContext, ClipboardProvider};
use imgui::ClipboardBackend;
#[cfg(target_os = "linux")]
use std::{
    io::Write,
    process::{Command, Stdio},
};

pub enum ClipboardSupport {
    Copypasta(ClipboardContext),
    #[cfg(target_os = "linux")]
    WlClipboard,
}

#[cfg(target_os = "linux")]
fn has_wl_clipboard() -> bool {
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
        return false;
    }

    let check = |bin: &str| {
        Command::new(bin)
            .arg("--version")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|status| status.success())
            .unwrap_or(false)
    };

    check("wl-copy") && check("wl-paste")
}

#[cfg(target_os = "linux")]
fn wl_paste() -> Option<String> {
    let output = Command::new("wl-paste")
        .arg("--no-newline")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if output.status.success() {
        String::from_utf8(output.stdout).ok()
    } else {
        None
    }
}

#[cfg(target_os = "linux")]
fn wl_copy(text: &str) {
    let mut cmd = Command::new("wl-copy");
    cmd.stdout(Stdio::null()).stderr(Stdio::null());

    if text.is_empty() {
        cmd.arg("--clear").stdin(Stdio::null());
    } else {
        cmd.stdin(Stdio::piped());
    }

    if let Ok(mut child) = cmd.spawn() {
        if !text.is_empty() {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(text.as_bytes());
            }
        }
        let _ = child.wait();
    }
}

pub fn init() -> Option<ClipboardSupport> {
    #[cfg(target_os = "linux")]
    if has_wl_clipboard() {
        return Some(ClipboardSupport::WlClipboard);
    }

    ClipboardContext::new().ok().map(ClipboardSupport::Copypasta)
}

impl ClipboardBackend for ClipboardSupport {
    fn get(&mut self) -> Option<String> {
        match self {
            ClipboardSupport::Copypasta(ctx) => ctx.get_contents().ok(),
            #[cfg(target_os = "linux")]
            ClipboardSupport::WlClipboard => wl_paste(),
        }
    }

    fn set(&mut self, text: &str) {
        match self {
            ClipboardSupport::Copypasta(ctx) => {
                let _ = ctx.set_contents(text.to_owned());
            }
            #[cfg(target_os = "linux")]
            ClipboardSupport::WlClipboard => wl_copy(text),
        }
    }
}
