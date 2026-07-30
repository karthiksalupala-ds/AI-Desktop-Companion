use msedge_tts::tts::{client::tokio_runtime::connect_async, SpeechConfig};
use rodio::{Decoder, OutputStream, Sink};
use std::io::Cursor;

pub async fn speak_edge(text: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut tts = connect_async().await?;
    
    let config = SpeechConfig {
        // Primary: en-US-AndrewNeural | Fallback: en-US-AriaNeural
        voice_name: "en-US-AndrewNeural".to_string(),
        audio_format: "audio-24khz-48kbitrate-mono-mp3".to_string(),
        pitch: 2,
        rate: -3,
        volume: 0,
    };
    let audio = tts.synthesize(text, &config).await?;

    let (_stream, stream_handle) = OutputStream::try_default()?;
    let sink = Sink::try_new(&stream_handle)?;
    
    // The msedge-tts synthesized audio has an audio_bytes field
    let cursor = Cursor::new(audio.audio_bytes);
    let source = Decoder::new(cursor)?;
    
    sink.append(source);
    sink.sleep_until_end();
    
    Ok(())
}
