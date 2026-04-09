use serde::Serialize;
use std::process::Command;

#[derive(Serialize)]
pub struct RunningApp {
    pub name: String,
    pub icon: Option<String>, // base64 PNG
}

#[tauri::command]
pub fn get_running_apps() -> Vec<RunningApp> {
    // Get process names + exe paths in one PowerShell call
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "Get-Process | Where-Object {$_.MainWindowTitle -ne ''} | \
             Group-Object ProcessName | \
             ForEach-Object { $p = $_.Group[0]; \"$($p.ProcessName)|$($p.Path)\" }",
        ])
        .output();

    let entries: Vec<(String, String)> = match output {
        Ok(out) => String::from_utf8_lossy(&out.stdout)
            .trim()
            .lines()
            .filter(|s| !s.is_empty())
            .map(|s| {
                let s = s.trim();
                let mut parts = s.splitn(2, '|');
                let name = parts.next().unwrap_or("").to_string();
                let path = parts.next().unwrap_or("").to_string();
                (name, path)
            })
            .filter(|(name, _)| !name.is_empty() && name != "NeoDashboard")
            .take(8)
            .collect(),
        Err(_) => vec![],
    };

    if entries.is_empty() {
        return vec![];
    }

    // Extract all icons in a single PowerShell call (batch = fast)
    let tmp_dir = std::env::temp_dir();
    let mut script = String::from("Add-Type -AssemblyName System.Drawing;\n");

    for (name, exe_path) in &entries {
        if exe_path.is_empty() {
            continue;
        }
        let sanitized = sanitize_name(name);
        let icon_path = tmp_dir.join(format!("neodash_{}.png", sanitized));
        script.push_str(&format!(
            "try {{ $i = [System.Drawing.Icon]::ExtractAssociatedIcon('{}'); \
             if ($i) {{ $i.ToBitmap().Save('{}', [System.Drawing.Imaging.ImageFormat]::Png) }} }} catch {{}};\n",
            exe_path.replace('\'', "''"),
            icon_path.to_string_lossy().replace('\'', "''")
        ));
    }

    let _ = Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .output();

    // Read extracted icons and build results
    entries
        .into_iter()
        .map(|(name, _)| {
            let sanitized = sanitize_name(&name);
            let icon_path = tmp_dir.join(format!("neodash_{}.png", sanitized));
            let icon = if icon_path.exists() {
                let data = std::fs::read(&icon_path).ok();
                let _ = std::fs::remove_file(&icon_path);
                data.map(|d| base64_encode(&d))
            } else {
                None
            };
            RunningApp { name, icon }
        })
        .collect()
}

fn sanitize_name(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect()
}

fn base64_encode(data: &[u8]) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::with_capacity(data.len() * 4 / 3 + 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        result.push(CHARS[((triple >> 18) & 0x3F) as usize] as char);
        result.push(CHARS[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            result.push(CHARS[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            result.push('=');
        }
        if chunk.len() > 2 {
            result.push(CHARS[(triple & 0x3F) as usize] as char);
        } else {
            result.push('=');
        }
    }
    result
}

#[tauri::command]
pub fn activate_app(name: String) -> Result<(), String> {
    Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!(
                "$proc = Get-Process -Name '{}' -ErrorAction SilentlyContinue | \
                 Where-Object {{$_.MainWindowHandle -ne 0}} | Select-Object -First 1; \
                 if ($proc) {{ \
                     Add-Type '[DllImport(\"user32.dll\")] public static extern bool SetForegroundWindow(IntPtr hWnd); \
                     [DllImport(\"user32.dll\")] public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);' \
                     -Name WinAPI -Namespace Win32 -PassThru | Out-Null; \
                     [Win32.WinAPI]::ShowWindow($proc.MainWindowHandle, 9); \
                     [Win32.WinAPI]::SetForegroundWindow($proc.MainWindowHandle); \
                 }}",
                name
            ),
        ])
        .spawn()
        .map_err(|e| format!("Failed to activate app: {}", e))?;
    Ok(())
}

#[tauri::command]
pub fn set_click_through(window: tauri::Window, ignore: bool) -> Result<(), String> {
    window
        .set_ignore_cursor_events(ignore)
        .map_err(|e| format!("Failed to set click-through: {}", e))?;
    Ok(())
}

#[tauri::command]
pub fn raise_overlay(window: tauri::Window) -> Result<(), String> {
    let _ = window.set_always_on_top(true);
    Ok(())
}
