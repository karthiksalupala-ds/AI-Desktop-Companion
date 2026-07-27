use std::process::Command;

pub fn speak_sapi(text: &str) {
    #[cfg(target_os = "windows")]
    {
        let safe: String = text.chars().map(|c| match c {
            '\'' | '"' | '`' | '$' | ';' | '|' | '&' => ' ',
            other => other,
        }).collect();

        let script = format!(
            "Add-Type -AssemblyName System.Speech; \
             $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; \
             $s.Rate = 0; $s.Volume = 80; $s.Speak('{}')",
            safe.replace('\'', "''")
        );

        let _ = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .status();
    }

    #[cfg(target_os = "macos")]
    { let _ = Command::new("say").arg(text).status(); }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if Command::new("spd-say").arg(text).status().is_err() {
            let _ = Command::new("espeak").arg(text).status();
        }
    }
}
