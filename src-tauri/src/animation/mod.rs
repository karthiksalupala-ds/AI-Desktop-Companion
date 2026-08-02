pub mod registry;

#[tauri::command]
pub fn read_animation_file(filename: String) -> Result<(String, Vec<u8>), String> {
    let resolved_name = registry::AnimationRegistry::resolve_filename(&filename);
    println!("[AnimationLoader] Requested '{}' → Resolved to '{}'", filename, resolved_name);
    let path = format!("C:\\projects\\pet\\playful-pup\\source\\{}", resolved_name);
    
    let bytes = std::fs::read(&path).map_err(|e| format!("Failed to read {} (resolved to {}): {}", filename, resolved_name, e))?;
    Ok((resolved_name, bytes))
}
