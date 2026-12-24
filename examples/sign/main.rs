/*
 * Date: 24DEC2026
 * Author: Jung Minkyu
 * Purpose: 배포 파일에 서명하는 개발자용 도구
 *
 * 쓰는 법은 docs/RELEASE.md에 있다.
 */

#[path = "../../src/crypto.rs"]
mod crypto;
mod key;

use pawmill::release::{hex, public_key, Manifest, Version};
use std::{
    error::Error,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

const USAGE: &str = "\
cargo run --release --example sign -- key <비밀 키를 저장할 경로>
cargo run --release --example sign -- sign <비밀 키 경로> <pawmill.exe 경로> [--change-key]";

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["key", path] => new_key(Path::new(path)),
        ["sign", key, exe] => sign(key, Path::new(exe), false),
        ["sign", key, exe, "--change-key"] => sign(key, Path::new(exe), true),
        _ => Err(USAGE.into()),
    }
}

fn repository() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn new_key(path: &Path) -> Result<(), Box<dyn Error>> {
    let public_path = repository().join("update.pub");
    let text = fs::read_to_string(&public_path)?;
    if public_key(&text).is_some() {
        return Err("update.pub에 이미 키가 있습니다. 바꾸려면 docs/RELEASE.md를 먼저 읽으세요.".into());
    }
    let path = std::path::absolute(path)?;
    let folder = path.parent().ok_or("저장할 경로가 잘못됐습니다.")?.canonicalize()?;
    if folder.starts_with(repository().canonicalize()?) {
        return Err("비밀 키는 저장소 바깥에 두어야 합니다.".into());
    }
    let (private, public) = key::generate().ok_or("키를 만들지 못했습니다.")?;
    // 이미 있는 파일은 덮어쓰지 않는다
    let mut f = File::create_new(&path)?;
    f.write_all(&private)?;
    f.sync_all()?;
    fs::write(&public_path, format!("{}\n{}\n", text.trim_end(), hex(&public)))?;
    println!("비밀 키: {}\n공개 키: {}", path.display(), public_path.display());
    println!("비밀 키를 다른 저장 장치에도 보관하고, 바뀐 update.pub을 커밋하세요.");
    Ok(())
}

fn sign(key: &str, exe: &Path, change_key: bool) -> Result<(), Box<dyn Error>> {
    let private = fs::read(key)?;
    let public = key::public(&private).ok_or("비밀 키 파일이 아닙니다.")?;
    let embedded = public_key(&fs::read_to_string(repository().join("update.pub"))?);
    if !cfg!(feature = "update-test") && (embedded.is_none() || (embedded != Some(public)) != change_key) {
        return Err(
            "비밀 키가 update.pub과 짝이 맞지 않습니다. 키를 바꾸는 중이라면 --change-key를 쓰세요.".into()
        );
    }
    let version = Version::current();
    if Command::new(exe).arg("--probe").status()?.code() != Some(version.probe_code()) {
        return Err(format!("{}이 {version} 배포용 빌드가 아닙니다. 다시 빌드하세요.", exe.display()).into());
    }
    let sha256 = crypto::sha256_file(exe).ok_or("실행 파일을 읽지 못했습니다.")?;
    let text = Manifest { version, size: fs::metadata(exe)?.len(), sha256 }.to_text();
    Manifest::parse(&text).ok_or("실행 파일이 너무 큽니다.")?;
    let signature = key::sign(&private, text.as_bytes()).ok_or("서명하지 못했습니다.")?;
    if !crypto::verify(&public, text.as_bytes(), &signature) {
        return Err("서명을 확인하지 못했습니다.".into());
    }
    let out = |name: &str| -> PathBuf { exe.with_file_name(name) };
    fs::write(out("update.txt"), &text)?;
    fs::write(out("update.sig"), &signature)?;
    println!("{text}\n릴리스에 올릴 파일:");
    for file in [exe.to_path_buf(), out("update.txt"), out("update.sig")] {
        println!("  {}", file.display());
    }
    Ok(())
}
