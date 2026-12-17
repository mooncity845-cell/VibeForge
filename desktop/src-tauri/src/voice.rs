use crate::engine::Result;
use base64::prelude::{Engine, BASE64_STANDARD};
use serde_json::{json, Value};
use std::{
    fs,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
pub const LANG: &str = "fr en es de it pt nl pl ru uk tr ar he hi bn id vi th ja ko zh sv da fi el";
fn hidden(command: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
}
pub fn run(action: &str, lang: &str, pcm: &str) -> Result<Value> {
    let root = dirs::data_local_dir()
        .ok_or("Profil introuvable")?
        .join("VibeForge2");
    let dir = root.join("voice-182");
    let model = dir.join("ggml-tiny.bin");
    let exe = dir.join("whisper-cli.exe");
    let ready = || exe.is_file() && model.is_file();
    match action {
        "check" => return Ok(json!(ready())),
        "install" => {
            if ready() {
                return Ok(json!(true));
            }
            fs::create_dir_all(&root).map_err(|e| e.to_string())?;
            let ps = std::env::var_os("SystemRoot")
                .map(std::path::PathBuf::from)
                .ok_or("Windows requis")?
                .join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
            let status = hidden(
                Command::new(ps)
                    .env_remove("PSModulePath")
                    .current_dir(&root)
                    .args([
                        "-NoProfile",
                        "-NonInteractive",
                        "-Command",
                        include_str!("voice.ps1"),
                    ]),
            )
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| e.to_string())?;
            #[cfg(test)]
            eprintln!("{}", String::from_utf8_lossy(&status.stderr));
            if !status.status.success() || !ready() {
                return Err("Installation impossible. Vérifie l’accès à GitHub et Hugging Face et l’espace disque.".into());
            }
            return Ok(json!(true));
        }
        "transcribe"
            if ready() && LANG.split_whitespace().any(|k| k == lang) && pcm.len() <= 2700000 => {}
        _ => return Err("Dictée indisponible".into()),
    }
    let audio = BASE64_STANDARD.decode(pcm).map_err(|_| "Audio incorrect")?;
    if audio.len() < 8000 || audio.len() > 1920000 || audio.len() % 2 != 0 {
        return Err("Dicte entre 0,25 et 60 secondes.".into());
    }
    let file = dir.join(format!("{}.wav", uuid::Uuid::new_v4()));
    let txt = file.with_extension("wav.txt");
    let result = (|| -> Result<Value> {
        fs::write(
            &file,
            crate::engine::pack_wave(audio, 0., 16000, 0., "speech")?.0,
        )
        .map_err(|e| e.to_string())?;
        let mut p = hidden(
            Command::new(&exe)
                .current_dir(&dir)
                .arg("-m")
                .arg(model)
                .args(["-l", lang, "-t", "2", "-nt", "-otxt", "-f"])
                .arg(&file),
        )
        .spawn()
        .map_err(|e| e.to_string())?;
        let start = Instant::now();
        loop {
            if let Some(status) = p.try_wait().map_err(|e| e.to_string())? {
                if !status.success() {
                    return Err("Échec du moteur vocal local".into());
                }
                break;
            }
            if start.elapsed() > Duration::from_secs(120) {
                let _ = p.kill();
                let _ = p.wait();
                return Err("Dictée trop longue pour ce processeur".into());
            }
            std::thread::sleep(Duration::from_millis(100))
        }
        let words = fs::read_to_string(&txt).map_err(|_| "Transcription indisponible")?;
        Ok(json!(words.trim()))
    })();
    let _ = fs::remove_file(file);
    let _ = fs::remove_file(txt);
    result
}

#[cfg(test)]
#[test]
#[ignore = "Network integration on a disposable Windows runner"]
fn public_speech_sample() {
    let f = std::env::var("VF_TEST_SAMPLE").unwrap();
    let bytes = fs::read(f).unwrap();
    let start = bytes.windows(4).position(|k| k == b"data").unwrap() + 8;
    run("install", "en", "").unwrap();
    let text = run("transcribe", "en", &BASE64_STANDARD.encode(&bytes[start..])).unwrap();
    assert!(text.to_string().to_ascii_lowercase().contains("country"));
    println!("Voice check OK");
}
