use std::fs;
use std::path::PathBuf;
use std::process::Command;

const EMBEDDED_APP: &str = include_str!("../OtterHTML.html");

fn open_in_browser(path: &PathBuf) {
    #[cfg(target_os = "windows")]
    let _ = Command::new("cmd")
        .args(["/C", "start", "", &path.to_string_lossy()])
        .spawn();

    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg(path).spawn();

    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = Command::new("xdg-open").arg(path).spawn();
}

fn main() {
    let target = std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("OtterHTML.html");

    if !target.exists() {
        fs::write(&target, EMBEDDED_APP).expect("No se pudo crear OtterHTML.html");
    }

    println!("OtterHTML (100% local, sin API ni servidor)");
    println!("Archivo: {}", target.display());
    println!("Abriendo en tu navegador predeterminado...");
    open_in_browser(&target);
}
