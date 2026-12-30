#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_updater::UpdaterExt;

#[derive(Serialize)]
struct UpdateInfo {
    available: bool,
    version: Option<String>,
    body: Option<String>,
}

#[tauri::command]
fn get_app_version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command]
async fn check_for_update(app: AppHandle) -> Result<UpdateInfo, String> {
    let updater = app.updater().map_err(|e| e.to_string())?;
    match updater.check().await.map_err(|e| e.to_string())? {
        Some(update) => Ok(UpdateInfo {
            available: true,
            version: Some(update.version),
            body: update.body,
        }),
        None => Ok(UpdateInfo {
            available: false,
            version: None,
            body: None,
        }),
    }
}

#[tauri::command]
async fn install_update(app: AppHandle) -> Result<(), String> {
    let updater = app.updater().map_err(|e| e.to_string())?;
    let update = updater
        .check()
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "No hay actualizaciones disponibles.".to_string())?;

    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| e.to_string())?;

    app.restart();
}

fn validate_external_url(raw: &str) -> Result<String, String> {
    let url = raw.trim();
    if url.is_empty() || url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("URL externa inválida.".to_string());
    }
    let rest = url
        .strip_prefix("https://")
        .ok_or_else(|| "Solo se permiten enlaces HTTPS.".to_string())?;
    let host = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if host != "github.com" && host != "developer.mozilla.org" {
        return Err(format!("Dominio externo no permitido: {host}"));
    }
    Ok(url.to_string())
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    let safe = validate_external_url(&url)?;
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", &safe])
            .spawn()
            .map_err(|e| format!("No se pudo abrir el navegador: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&safe)
            .spawn()
            .map_err(|e| format!("No se pudo abrir el navegador: {e}"))?;
        Ok(())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(&safe)
            .spawn()
            .map_err(|e| format!("No se pudo abrir el navegador: {e}"))?;
        Ok(())
    }
}

const MAX_IO_BYTES: u64 = 10 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExportKind {
    Json,
    Html,
    Zip,
}

impl ExportKind {
    #[cfg(target_os = "windows")]
    fn dialog_title(self) -> &'static str {
        match self {
            Self::Json => "Exportar progreso de OtterHTML",
            Self::Html => "Guardar documento HTML — OtterHTML",
            Self::Zip => "Exportar proyecto ZIP — OtterHTML",
        }
    }

    #[cfg(target_os = "windows")]
    fn dialog_filter(self) -> &'static str {
        match self {
            Self::Json => "Archivo JSON (*.json)|*.json",
            Self::Html => "Documento HTML (*.html)|*.html",
            Self::Zip => "Archivo ZIP (*.zip)|*.zip",
        }
    }

    #[cfg(target_os = "windows")]
    fn default_ext(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Html => "html",
            Self::Zip => "zip",
        }
    }
}

fn validate_export_filename(
    raw: &str,
    allowed: &[ExportKind],
) -> Result<(String, ExportKind), String> {
    let name = raw.trim();
    if name.is_empty() || name != raw || name.len() > 128 {
        return Err("Nombre de archivo inválido.".to_string());
    }
    if name.contains("..")
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        return Err("El nombre de archivo contiene caracteres no permitidos.".to_string());
    }
    let lower = name.to_ascii_lowercase();
    let kind = if lower.ends_with(".json") {
        ExportKind::Json
    } else if lower.ends_with(".html") {
        ExportKind::Html
    } else if lower.ends_with(".zip") {
        ExportKind::Zip
    } else {
        return Err("Extensión de archivo no permitida.".to_string());
    };
    if !allowed.contains(&kind) {
        return Err("Tipo de archivo no permitido para esta operación.".to_string());
    }
    Ok((name.to_string(), kind))
}

fn validate_progress_payload(contents: &str) -> Result<(), String> {
    if contents.len() as u64 > MAX_IO_BYTES {
        return Err("El archivo supera el tamaño máximo permitido (10 MB).".to_string());
    }
    match serde_json::from_str::<serde_json::Value>(contents) {
        Ok(serde_json::Value::Object(_)) => Ok(()),
        _ => Err("El contenido no es un objeto JSON válido.".to_string()),
    }
}

fn validate_html_payload(contents: &str) -> Result<(), String> {
    if contents.len() as u64 > MAX_IO_BYTES {
        return Err("El archivo supera el tamaño máximo permitido (10 MB).".to_string());
    }
    if contents.trim().is_empty() {
        return Err("El documento HTML está vacío.".to_string());
    }
    Ok(())
}

fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Datos base64 vacíos.".to_string());
    }
    let max_b64_len = ((MAX_IO_BYTES as usize) / 3 + 2) * 4;
    if trimmed.len() > max_b64_len || !trimmed.len().is_multiple_of(4) {
        return Err("Longitud de datos base64 inválida o superior a 10 MB.".to_string());
    }
    fn val(b: u8) -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let bytes = trimmed.as_bytes();
    let mut out = Vec::with_capacity((bytes.len() / 4) * 3);
    let (quads, _) = bytes.as_chunks::<4>();
    let chunks = quads.len();
    for (idx, chunk) in quads.iter().enumerate() {
        let is_last = idx + 1 == chunks;
        let pad = if chunk[2] == b'=' && chunk[3] == b'=' {
            2
        } else if chunk[3] == b'=' {
            1
        } else {
            0
        };
        if pad > 0 && !is_last {
            return Err("Relleno base64 fuera de lugar.".to_string());
        }
        if chunk[0] == b'=' || chunk[1] == b'=' || (chunk[2] == b'=' && chunk[3] != b'=') {
            return Err("Secuencia base64 inválida.".to_string());
        }
        let a = val(chunk[0]).ok_or_else(|| "Carácter base64 inválido.".to_string())?;
        let b = val(chunk[1]).ok_or_else(|| "Carácter base64 inválido.".to_string())?;
        let c = if pad == 2 {
            0
        } else {
            val(chunk[2]).ok_or_else(|| "Carácter base64 inválido.".to_string())?
        };
        let d = if pad >= 1 {
            0
        } else {
            val(chunk[3]).ok_or_else(|| "Carácter base64 inválido.".to_string())?
        };
        let triple = ((a as u32) << 18) | ((b as u32) << 12) | ((c as u32) << 6) | (d as u32);
        out.push(((triple >> 16) & 0xff) as u8);
        if pad < 2 {
            out.push(((triple >> 8) & 0xff) as u8);
        }
        if pad == 0 {
            out.push((triple & 0xff) as u8);
        }
    }
    if out.len() as u64 > MAX_IO_BYTES {
        return Err("El archivo supera el tamaño máximo permitido (10 MB).".to_string());
    }
    Ok(out)
}

fn validate_zip_payload(bytes: &[u8]) -> Result<(), String> {
    if bytes.len() as u64 > MAX_IO_BYTES {
        return Err("El archivo supera el tamaño máximo permitido (10 MB).".to_string());
    }
    if bytes.len() < 22 || (&bytes[..4] != b"PK\x03\x04" && &bytes[..4] != b"PK\x05\x06") {
        return Err("El contenido no es un archivo ZIP válido.".to_string());
    }
    Ok(())
}

#[cfg(any(target_os = "windows", test))]
fn read_progress_file_checked(path: &std::path::Path) -> Result<String, String> {
    let meta = std::fs::metadata(path)
        .map_err(|e| format!("No se pudo leer el archivo seleccionado: {e}"))?;
    if meta.len() > MAX_IO_BYTES {
        return Err("El archivo supera el tamaño máximo permitido (10 MB).".to_string());
    }
    std::fs::read_to_string(path)
        .map_err(|e| format!("No se pudo leer el archivo seleccionado: {e}"))
}

#[cfg(target_os = "windows")]
fn run_powershell_dialog(script: &str, envs: &[(&str, &str)]) -> Result<Option<String>, String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let mut cmd = std::process::Command::new("powershell.exe");
    cmd.args(["-NoProfile", "-STA", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let output = cmd
        .output()
        .map_err(|e| format!("No se pudo abrir el diálogo de archivos: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let detail = stderr.trim();
        if detail.is_empty() {
            return Err("El diálogo de archivos terminó con error.".to_string());
        }
        return Err(format!("No se pudo abrir el diálogo de archivos: {detail}"));
    }
    let raw = String::from_utf8(output.stdout)
        .map_err(|_| "La ruta seleccionada contiene caracteres inválidos.".to_string())?;
    let path = raw.trim_matches(|c| c == '\r' || c == '\n');
    if path.is_empty() {
        Ok(None)
    } else {
        Ok(Some(path.to_string()))
    }
}

#[cfg(target_os = "windows")]
fn pick_save_path(default_name: &str, kind: ExportKind) -> Result<Option<String>, String> {
    const SCRIPT: &str = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Windows.Forms
$owner = New-Object System.Windows.Forms.Form
$owner.TopMost = $true
$owner.StartPosition = 'Manual'
$owner.Location = New-Object System.Drawing.Point(-32000, -32000)
$owner.Size = New-Object System.Drawing.Size(1, 1)
$owner.ShowInTaskbar = $false
$dlg = New-Object System.Windows.Forms.SaveFileDialog
$dlg.Title = $env:OTTER_DLG_TITLE
$dlg.Filter = $env:OTTER_DLG_FILTER
$dlg.DefaultExt = $env:OTTER_DLG_EXT
$dlg.AddExtension = $true
$dlg.OverwritePrompt = $true
$dlg.FileName = $env:OTTER_DEFAULT_NAME
$downloads = Join-Path $env:USERPROFILE 'Downloads'
if (Test-Path $downloads) { $dlg.InitialDirectory = $downloads }
try {
  if ($dlg.ShowDialog($owner) -eq [System.Windows.Forms.DialogResult]::OK) {
    [Console]::Out.Write($dlg.FileName)
  }
} finally {
  $dlg.Dispose()
  $owner.Dispose()
}
"#;
    run_powershell_dialog(
        SCRIPT,
        &[
            ("OTTER_DEFAULT_NAME", default_name),
            ("OTTER_DLG_TITLE", kind.dialog_title()),
            ("OTTER_DLG_FILTER", kind.dialog_filter()),
            ("OTTER_DLG_EXT", kind.default_ext()),
        ],
    )
}

#[cfg(target_os = "windows")]
fn pick_open_json_path() -> Result<Option<String>, String> {
    const SCRIPT: &str = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Windows.Forms
$owner = New-Object System.Windows.Forms.Form
$owner.TopMost = $true
$owner.StartPosition = 'Manual'
$owner.Location = New-Object System.Drawing.Point(-32000, -32000)
$owner.Size = New-Object System.Drawing.Size(1, 1)
$owner.ShowInTaskbar = $false
$dlg = New-Object System.Windows.Forms.OpenFileDialog
$dlg.Title = 'Importar progreso de OtterHTML'
$dlg.Filter = 'Archivo JSON (*.json)|*.json'
$dlg.CheckFileExists = $true
$dlg.Multiselect = $false
$downloads = Join-Path $env:USERPROFILE 'Downloads'
if (Test-Path $downloads) { $dlg.InitialDirectory = $downloads }
try {
  if ($dlg.ShowDialog($owner) -eq [System.Windows.Forms.DialogResult]::OK) {
    [Console]::Out.Write($dlg.FileName)
  }
} finally {
  $dlg.Dispose()
  $owner.Dispose()
}
"#;
    run_powershell_dialog(SCRIPT, &[])
}

#[tauri::command]
async fn save_text_file(filename: String, contents: String) -> Result<Option<String>, String> {
    let (safe_name, kind) =
        validate_export_filename(&filename, &[ExportKind::Json, ExportKind::Html])?;
    match kind {
        ExportKind::Json => validate_progress_payload(&contents)?,
        ExportKind::Html => validate_html_payload(&contents)?,
        ExportKind::Zip => {
            return Err("Usa save_binary_file para archivos ZIP.".to_string());
        }
    }
    #[cfg(target_os = "windows")]
    {
        tauri::async_runtime::spawn_blocking(move || {
            let Some(path) = pick_save_path(&safe_name, kind)? else {
                return Ok(None);
            };
            std::fs::write(&path, contents.as_bytes())
                .map_err(|e| format!("No se pudo guardar el archivo: {e}"))?;
            Ok(Some(path))
        })
        .await
        .map_err(|e| format!("Error al guardar el archivo: {e}"))?
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = safe_name;
        Err("El diálogo nativo de guardado solo está disponible en Windows.".to_string())
    }
}

#[tauri::command]
async fn save_binary_file(filename: String, data_base64: String) -> Result<Option<String>, String> {
    let (safe_name, kind) = validate_export_filename(&filename, &[ExportKind::Zip])?;
    let bytes = decode_base64(&data_base64)?;
    validate_zip_payload(&bytes)?;
    #[cfg(target_os = "windows")]
    {
        tauri::async_runtime::spawn_blocking(move || {
            let Some(path) = pick_save_path(&safe_name, kind)? else {
                return Ok(None);
            };
            std::fs::write(&path, &bytes)
                .map_err(|e| format!("No se pudo guardar el archivo ZIP: {e}"))?;
            Ok(Some(path))
        })
        .await
        .map_err(|e| format!("Error al exportar el archivo ZIP: {e}"))?
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (safe_name, kind);
        Err("El diálogo nativo de guardado solo está disponible en Windows.".to_string())
    }
}

#[tauri::command]
async fn open_progress_file() -> Result<Option<String>, String> {
    #[cfg(target_os = "windows")]
    {
        tauri::async_runtime::spawn_blocking(move || {
            let Some(path) = pick_open_json_path()? else {
                return Ok(None);
            };
            let text = read_progress_file_checked(std::path::Path::new(&path))?;
            Ok(Some(text))
        })
        .await
        .map_err(|e| format!("Error al importar el progreso: {e}"))?
    }
    #[cfg(not(target_os = "windows"))]
    {
        Err("El diálogo nativo de apertura solo está disponible en Windows.".to_string())
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            get_app_version,
            check_for_update,
            install_update,
            open_external_url,
            save_text_file,
            save_binary_file,
            open_progress_file
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar OtterHTML");
}

#[cfg(test)]
mod tests {
    use super::{
        decode_base64, read_progress_file_checked, validate_export_filename, validate_external_url,
        validate_html_payload, validate_progress_payload, validate_zip_payload, ExportKind,
        MAX_IO_BYTES,
    };

    #[test]
    fn allows_github_and_mdn_https() {
        assert!(validate_external_url(
            "https://github.com/Kurobanyi/OtterHTML/issues/new?title=test&body=ok"
        )
        .is_ok());
        assert!(validate_external_url("https://developer.mozilla.org/es/").is_ok());
    }

    #[test]
    fn rejects_non_https_and_other_hosts() {
        assert!(validate_external_url("http://github.com/Kurobanyi/OtterHTML").is_err());
        assert!(validate_external_url("https://example.com/").is_err());
        assert!(validate_external_url("javascript:alert(1)").is_err());
        assert!(validate_external_url("https://github.com.evil.com/").is_err());
        assert!(validate_external_url("https://github.com/\nfoo").is_err());
    }

    #[test]
    fn validates_export_filenames_and_extensions() {
        let allowed_text = &[ExportKind::Json, ExportKind::Html];
        assert_eq!(
            validate_export_filename("OtterHTML-progreso-2026-12-30.json", allowed_text).unwrap(),
            (
                "OtterHTML-progreso-2026-12-30.json".to_string(),
                ExportKind::Json
            )
        );
        assert_eq!(
            validate_export_filename("mi-pagina.html", allowed_text).unwrap(),
            ("mi-pagina.html".to_string(), ExportKind::Html)
        );
        assert_eq!(
            validate_export_filename("proyecto-otterhtml.zip", &[ExportKind::Zip]).unwrap(),
            ("proyecto-otterhtml.zip".to_string(), ExportKind::Zip)
        );
        assert!(validate_export_filename("proyecto-otterhtml.zip", allowed_text).is_err());
        assert!(validate_export_filename("../evil.html", allowed_text).is_err());
        assert!(validate_export_filename("C:\\temp\\a.json", allowed_text).is_err());
        assert!(validate_export_filename("script.exe", allowed_text).is_err());
        assert!(validate_export_filename("a b.html", allowed_text).is_err());
    }

    #[test]
    fn validates_text_and_zip_payloads() {
        assert!(validate_progress_payload(r#"{"app":"OtterHTML","formato":1}"#).is_ok());
        assert!(validate_progress_payload("[1,2,3]").is_err());
        assert!(validate_html_payload("<!DOCTYPE html><h1>Hola</h1>").is_ok());
        assert!(validate_html_payload("   ").is_err());

        let mut empty_zip = vec![b'P', b'K', 0x05, 0x06];
        empty_zip.resize(22, 0);
        assert!(validate_zip_payload(&empty_zip).is_ok());
        assert!(validate_zip_payload(b"not a zip file at all!!").is_err());
    }

    #[test]
    fn decodes_base64_and_rejects_invalid() {
        assert_eq!(decode_base64("SG9sYQ==").unwrap(), b"Hola");
        assert_eq!(
            decode_base64("UEsFBgAAAAAAAAAAAAAAAAAAAAAAAA==")
                .unwrap()
                .len(),
            22
        );
        assert!(decode_base64("abc").is_err());
        assert!(decode_base64("SG9=YQ==").is_err());
        assert!(decode_base64("SG9$").is_err());
    }

    #[test]
    fn reads_progress_file_with_size_limit() {
        let dir = std::env::temp_dir();
        let ok_path = dir.join("otterhtml_test_ok.json");
        std::fs::write(&ok_path, r#"{"app":"OtterHTML"}"#).unwrap();
        assert_eq!(
            read_progress_file_checked(&ok_path).unwrap(),
            r#"{"app":"OtterHTML"}"#
        );
        let _ = std::fs::remove_file(&ok_path);

        let big_path = dir.join("otterhtml_test_big.json");
        let file = std::fs::File::create(&big_path).unwrap();
        file.set_len(MAX_IO_BYTES + 1).unwrap();
        drop(file);
        assert!(read_progress_file_checked(&big_path).is_err());
        let _ = std::fs::remove_file(&big_path);
    }
}
