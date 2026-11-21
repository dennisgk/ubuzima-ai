use std::{io::Write, path::Path};
pub fn write_wav(path: &Path, samples: &[f32], rate: u32) -> Result<(), String> {
    let bytes = (samples.len() * 2) as u32;
    let mut file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    for data in [
        b"RIFF".as_slice(),
        &(36 + bytes).to_le_bytes(),
        b"WAVEfmt ",
        &16u32.to_le_bytes(),
        &1u16.to_le_bytes(),
        &1u16.to_le_bytes(),
        &rate.to_le_bytes(),
        &(rate * 2).to_le_bytes(),
        &2u16.to_le_bytes(),
        &16u16.to_le_bytes(),
        b"data",
        &bytes.to_le_bytes(),
    ] {
        file.write_all(data).map_err(|e| e.to_string())?;
    }
    for sample in samples {
        file.write_all(&((sample.clamp(-1., 1.) * 32767.) as i16).to_le_bytes())
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
pub fn read_wav(path: &Path) -> Result<(Vec<f32>, u32), String> {
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    if data.len() < 44 || &data[..4] != b"RIFF" || &data[8..12] != b"WAVE" {
        return Err("Expected PCM WAV".into());
    }
    let mut pos = 12;
    let mut rate = 0;
    let mut channels = 0;
    let mut bits = 0;
    let mut pcm = vec![];
    while pos + 8 <= data.len() {
        let n = u32::from_le_bytes(data[pos + 4..pos + 8].try_into().unwrap()) as usize;
        let start = pos + 8;
        let end = start.checked_add(n).ok_or("WAV overflow")?;
        if end > data.len() {
            return Err("Truncated WAV".into());
        }
        match &data[pos..pos + 4] {
            b"fmt " if n >= 16 => {
                if u16::from_le_bytes(data[start..start + 2].try_into().unwrap()) != 1 {
                    return Err("Expected 16-bit PCM WAV".into());
                }
                channels =
                    u16::from_le_bytes(data[start + 2..start + 4].try_into().unwrap()) as usize;
                rate = u32::from_le_bytes(data[start + 4..start + 8].try_into().unwrap());
                bits = u16::from_le_bytes(data[start + 14..start + 16].try_into().unwrap());
            }
            b"data" => pcm = data[start..end].to_vec(),
            _ => {}
        }
        pos = end + (n % 2);
    }
    if bits != 16 || channels == 0 || rate == 0 {
        return Err("Expected 16-bit PCM WAV".into());
    }
    let samples = pcm
        .chunks_exact(channels * 2)
        .map(|frame| {
            frame
                .chunks_exact(2)
                .map(|s| i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.)
                .sum::<f32>()
                / channels as f32
        })
        .collect();
    Ok((samples, rate))
}
