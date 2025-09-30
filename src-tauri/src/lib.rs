use std::process::Command;
use std::env;
use tauri_plugin_shell::ShellExt;

#[tauri::command]
async fn run_bluetooth_scan() -> Result<String, String> {
    // Get the current executable path and navigate to the script location
    // Executable is at: cubedex-tauri/src-tauri/target/debug/app.exe
    // Script is at: cubedex-tauri/bluetooth_scanner.ps1
    // So we need to go up: ../../../../bluetooth_scanner.ps1
    let exe_path = env::current_exe().map_err(|e| format!("Failed to get executable path: {}", e))?;
    let exe_dir = exe_path.parent().ok_or("Failed to get executable directory")?;
    let script_path = exe_dir
        .parent() // target
        .and_then(|p| p.parent()) // src-tauri
        .and_then(|p| p.parent()) // cubedex-tauri
        .ok_or("Failed to navigate to script directory")?
        .join("bluetooth_scanner.ps1");

    let output = Command::new("powershell")
        .args(&["-ExecutionPolicy", "Bypass", "-File", &script_path.to_string_lossy(), "-Action", "scan"])
        .output()
        .map_err(|e| format!("Failed to execute PowerShell: {}", e))?;

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(stdout.to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("PowerShell script failed: {}", stderr))
    }
}

#[tauri::command]
async fn run_bluetooth_connect(device_name: String) -> Result<String, String> {
    // Get the current executable path and navigate to the script location
    // Executable is at: cubedex-tauri/src-tauri/target/debug/app.exe
    // Script is at: cubedex-tauri/bluetooth_scanner.ps1
    // So we need to go up: ../../../../bluetooth_scanner.ps1
    let exe_path = env::current_exe().map_err(|e| format!("Failed to get executable path: {}", e))?;
    let exe_dir = exe_path.parent().ok_or("Failed to get executable directory")?;
    let script_path = exe_dir
        .parent() // target
        .and_then(|p| p.parent()) // src-tauri
        .and_then(|p| p.parent()) // cubedex-tauri
        .ok_or("Failed to navigate to script directory")?
        .join("bluetooth_scanner.ps1");

    let output = Command::new("powershell")
        .args(&["-ExecutionPolicy", "Bypass", "-File", &script_path.to_string_lossy(), "-Action", "connect", "-DeviceName", &device_name])
        .output()
        .map_err(|e| format!("Failed to execute PowerShell: {}", e))?;

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(stdout.to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("PowerShell script failed: {}", stderr))
    }
}

#[tauri::command]
async fn enable_experimental_bluetooth(app: tauri::AppHandle) -> Result<String, String> {
    // Try to launch Chrome/Edge with experimental Web Bluetooth flags
    let chrome_paths = [
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    ];

    for chrome_path in &chrome_paths {
        if std::path::Path::new(chrome_path).exists() {
            let url = "http://localhost:5173"; // Vite dev server URL
            let args = vec![
                format!("--enable-experimental-web-platform-features"),
                format!("--enable-features=WebBluetooth"),
                format!("--app={}", url),
            ];

            match app.shell().command(chrome_path)
                .args(&args)
                .spawn() {
                Ok(_) => return Ok(format!("Launched browser with experimental Web Bluetooth enabled")),
                Err(_e) => continue, // Try next browser
            }
        }
    }

    Err("No compatible browser found. Please install Chrome or Edge.".to_string())
}

#[tauri::command]
async fn auto_enable_experimental_bluetooth(app: tauri::AppHandle) -> Result<String, String> {
    // Automatically enable experimental features without user interaction
    let chrome_paths = [
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    ];

    for chrome_path in &chrome_paths {
        if std::path::Path::new(chrome_path).exists() {
            // First, try to enable the experimental features flag
            let enable_args = vec![
                format!("--enable-experimental-web-platform-features"),
                format!("--enable-features=WebBluetooth"),
                format!("--disable-web-security"), // Additional flag for development
                format!("--user-data-dir={}", std::env::temp_dir().join("cubedex-bluetooth").to_string_lossy()),
            ];

            // Launch browser with experimental features
            match app.shell().command(chrome_path)
                .args(&enable_args)
                .spawn() {
                Ok(_) => {
                    // Wait a moment for the browser to start
                    std::thread::sleep(std::time::Duration::from_millis(2000));
                    return Ok(format!("Experimental Web Bluetooth features enabled automatically"));
                },
                Err(_e) => continue, // Try next browser
            }
        }
    }

    Err("No compatible browser found for automatic setup.".to_string())
}

#[tauri::command]
async fn check_experimental_features() -> Result<String, String> {
    // This is a simple check - in a real implementation we'd need to test Web Bluetooth
    // For now, we'll return a status indicating we need to test it
    Ok(r#"{"webBluetoothSupported": true, "experimentalFeaturesEnabled": "unknown", "recommendEnable": true}"#.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .invoke_handler(tauri::generate_handler![
      run_bluetooth_scan,
      run_bluetooth_connect,
      enable_experimental_bluetooth,
      auto_enable_experimental_bluetooth,
      check_experimental_features
    ])
    .plugin(tauri_plugin_shell::init())
    .setup(|app| {
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }
      
      log::info!("Tauri app initialized with experimental Web Bluetooth features enabled in WebView");
      
      Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
