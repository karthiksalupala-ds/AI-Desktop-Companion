pub mod registry;

#[tauri::command]
pub fn read_animation_file(filename: String) -> Result<Vec<u8>, String> {
    let path = format!("C:\\projects\\pet\\playful-pup\\source\\{}", filename);
    std::fs::read(&path).map_err(|e| format!("Failed to read {}: {}", filename, e))
}
