// Fixed downloads only. No shell, runtime package manager or elevation.
use super::*;
use std::io::Write;
use reqwest::header::{CONTENT_RANGE, RANGE};

const CPU_URL: &str = "https://github.com/ggml-org/llama.cpp/releases/download/b11193/llama-b11193-bin-win-cpu-x64.zip";
const CPU_HASH: &str = "1110e183589e0e2ac5b365fb5c3c4a7e149e0760c1989cac18ee426b08e5813a";
const MODEL_URL: &str = "https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF/resolve/main/qwen2.5-coder-1.5b-instruct-q4_k_m.gguf?download=true";
const DIR: &str = "cpu-b11193";
const MODEL_LIMIT: u64 = 1_200_000_000;
const IO: &str = "Écriture impossible. Vérifie les droits et l’espace disponible sur le disque.";
const NETWORK: &str = "Téléchargement interrompu. Vérifie Internet puis clique sur Reprendre.";
pub(super) fn engine(root: &Path) -> PathBuf { root.join(DIR).join("llama-server.exe") }
fn publisher(url: &url::Url) -> bool {
    let host = url.host_str().unwrap_or("");
    url.scheme()=="https" && url.port_or_known_default()==Some(443)
        && url.username().is_empty() && url.password().is_none()
        && (matches!(host,"github.com"|"release-assets.githubusercontent.com"|
             "objects.githubusercontent.com"|"huggingface.co"|"hf.co")
            || host.ends_with(".hf.co") || host.ends_with(".huggingface.co"))
}
fn digest(p:&Path, check:&impl Fn()->Result<()>) -> Result<String> {
    let mut file=fs::File::open(p).map_err(|_|IO)?;
    let mut hash=Sha256::new();
    let mut buf=vec![0u8;1024*1024];
    loop {
        check()?;
        let n=file.read(&mut buf).map_err(|_|IO)?;
        if n==0 {break}
        hash.update(&buf[..n]);
    }
    Ok(hash.finalize().iter().map(|b|format!("{b:02x}")).collect())
}
fn fetch(path:&Path, url:&str, hash:&str, limit:u64, label:&str,
    check:&impl Fn()->Result<()>, report:&impl Fn(&str,u64,u64)) -> Result<()> {
    check()?;
    let size=match path.symlink_metadata() {
        Ok(m) if m.is_file() && m.len()<=limit => m.len(),
        Ok(_)=>return Err("Fichier temporaire incompatible.".into()),
        Err(e) if e.kind()==std::io::ErrorKind::NotFound=>0,
        Err(_)=>return Err(IO.into())
    };
    report(label,size,limit);
    if size>0 && digest(path,check)?==hash{return Ok(())}
    let client=Client::builder().https_only(true).user_agent("VibeForge-Qwen")
        .redirect(Policy::custom(|a| if a.previous().len()<8 && publisher(a.url()) {a.follow()} else {a.stop()}))
        .connect_timeout(Duration::from_secs(20)).timeout(Duration::from_secs(3600))
        .build().map_err(|_|NETWORK)?;
    let mut request=client.get(url);
    if size>0 {request=request.header(RANGE,format!("bytes={size}-"));}
    let mut response=request.send().map_err(|_|NETWORK)?;
    check()?;
    let mut done=match response.status().as_u16(){
        200 => 0,
        206 if response.headers().get(CONTENT_RANGE).and_then(|v|v.to_str().ok())
            .is_some_and(|s|s.starts_with(&format!("bytes {size}-"))) => size,
        416 if size>0 => {
            fs::remove_file(path).map_err(|_|IO)?;
            return Err("Téléchargement partiel invalide. Clique sur Reprendre.".into())
        }
        code=>return Err(format!("Téléchargement refusé (HTTP {code}). Réessaie plus tard.")),
    };
    let total=response.content_length().map(|s|s.saturating_add(done)).unwrap_or(limit);
    if total>limit{return Err("Taille de téléchargement incorrecte.".into())}
    let mut file=fs::OpenOptions::new().create(true).write(true).truncate(done==0).append(done!=0)
        .open(path).map_err(|_|IO)?;
    let mut buf=vec![0u8;256*1024];
    let mut last=Instant::now();
    loop {
        check()?;
        let n=response.read(&mut buf).map_err(|_|NETWORK)?;
        if n==0 {break}
        check()?;
        done+=n as u64;
        if done>limit{return Err("Fichier trop volumineux.".into())}
        file.write_all(&buf[..n]).map_err(|_|IO)?;
        if last.elapsed()>=Duration::from_millis(300) {
            report(label,done,total);
            last=Instant::now();
        }
    }
    file.sync_all().map_err(|_|IO)?;
    drop(file);
    report("Vérification du fichier",done,done);
    if digest(path,check)?!=hash {
        let _=fs::remove_file(path);
        return Err("Le fichier téléchargé ne correspond pas à la version attendue. Installation bloquée.".into())
    }
    Ok(())
}
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}
}
fn unpack(root:&Path,archive:&Path,check:&impl Fn()->Result<()>) -> Result<()> {
    let stage=root.join(uuid::Uuid::new_v4().simple().to_string());
    fs::create_dir(&stage).map_err(|_|IO)?;
    let _guard=Temp(stage.clone());
    let tar=PathBuf::from(env::var_os("SystemRoot").ok_or("Windows requis")?).join("System32/tar.exe");
    let mut cmd=Command::new(tar);
    cmd.arg("-xf").arg(archive).arg("-C").arg(&stage)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    if !cmd.status().is_ok_and(|s|s.success()){return Err("Extraction de llama.cpp impossible avec tar.exe.".into())}
    check()?;
    let folder=if stage.join("llama-server.exe").is_file() {stage.clone()} else {
        fs::read_dir(&stage).map_err(|_|IO)?.flatten().map(|e|e.path())
            .find(|p|p.join("llama-server.exe").is_file()).ok_or("Moteur absent de l’archive.")?
    };
    let dest=root.join(DIR);
    if dest.exists() {return Err("Dossier du moteur incomplet. Vérifie le dossier cpu-b11193.".into())}
    fs::rename(folder,dest).map_err(|_|IO)?;
    Ok(())
}
fn reuse(dir:&Path, check:&impl Fn()->Result<()>) -> Result<bool> {
    let mut paths=Vec::new();
    if let Some(downloads)=dirs::download_dir(){paths.push(downloads.join(BASE))}
    for home in [dirs::download_dir(),dirs::document_dir(),dirs::desktop_dir(),dirs::home_dir()].into_iter().flatten(){
        paths.push(home.join("StudioMind/modeles").join(BASE));
    }
    for p in paths {
        check()?;
        if !p.symlink_metadata().is_ok_and(|m|m.is_file() && m.len()<=MODEL_LIMIT) {continue}
        if digest(&p,check).as_deref()!=Ok(HASH){continue}
        check()?;
        let tmp=dir.join(format!("{}.copy",uuid::Uuid::new_v4()));
        fs::copy(p,&tmp).map_err(|_|IO)?;
        if let Err(e)=check(){let _=fs::remove_file(tmp);return Err(e)}
        fs::rename(tmp,dir.join(BASE)).map_err(|_|IO)?;
        return Ok(true)
    }
    Ok(false)
}
pub(super) fn ensure(state:&State,ticket:u64,report:impl Fn(&str,u64,u64)) -> Result<()> {
    let dir=root()?;
    let check=||state.lock().unwrap().current(ticket);
    check()?;
    fs::create_dir_all(&dir).map_err(|_|IO)?;
    if binary().is_none(){
        let zip=dir.join("cpu-b11193.zip.part");
        fetch(&zip,CPU_URL,CPU_HASH,18_579_356,"Téléchargement de llama.cpp",&check,&report)?;
        check()?;
        report("Installation du moteur CPU",0,0);
        unpack(&dir,&zip,&check)?;
        let _=fs::remove_file(zip);
    }
    if !dir.join(BASE).is_file(){
        report("Recherche du modèle sur ce PC",0,0);
        if !reuse(&dir,&check)? {
            let tmp=dir.join("qwen-vf.gguf.part");
            fetch(&tmp,MODEL_URL,HASH,MODEL_LIMIT,"Téléchargement de Qwen",&check,&report)?;
            check()?;
            fs::rename(tmp,dir.join(BASE)).map_err(|_|IO)?;
        }
    }
    check()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restrict_downloads() {
        for s in [CPU_URL,MODEL_URL,"https://cas-bridge.xethub.hf.co/data"] {
            assert!(publisher(&url::Url::parse(s).unwrap()));
        }
        for s in ["https://github.com.evil.example","http://huggingface.co","https://fakehf.co","https://evil@github.com"] {
            assert!(!publisher(&url::Url::parse(s).unwrap()));
        }
    }
    #[test]
    fn verified_cache_works_offline_and_respects_cancellation() {
        let path=env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::write(&path,b"abc").unwrap();
        let hash="ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(fetch(&path,MODEL_URL,hash,3,"",&||Ok(()),&|_,_,_|{}).is_ok());
        assert!(fetch(&path,MODEL_URL,hash,3,"",&||Err(CANCEL.into()),&|_,_,_|{}).is_err());
        assert!(fetch(&path,MODEL_URL,hash,2,"",&||Ok(()),&|_,_,_|{}).is_err());
        fs::remove_file(path).unwrap();
    }
}

#[cfg(all(test,windows))]
#[test]
fn windows_zip_layout_and_existing_directory() {
    let dir=env::temp_dir().join(format!("VF moteur {}",uuid::Uuid::new_v4()));
    fs::create_dir_all(dir.join("bin")).unwrap();
    let _guard=Temp(dir.clone());
    fs::write(dir.join("bin/llama-server.exe"),b"test fixture").unwrap();
    let tar=PathBuf::from(env::var_os("SystemRoot").unwrap()).join("System32/tar.exe");
    assert!(Command::new(tar).current_dir(&dir)
        .args(["-a","-cf","example.zip","bin"]).status().unwrap().success());
    let archive=dir.join("example.zip");
    unpack(&dir,&archive,&||Ok(())).unwrap();
    assert_eq!(fs::read(engine(&dir)).unwrap(),b"test fixture");
    assert!(unpack(&dir,&archive,&||Ok(())).is_err());
}
