//! 강의용 실무 예제: 임시 작업 폴더. 중간에 실패해도 반드시 지운다.
//! 실행: cargo run -p raii --example raii-example
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

struct TempDir(PathBuf);

impl TempDir {
    fn create(name: &str) -> io::Result<Self> {
        let path = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
        fs::create_dir_all(&path)?;
        Ok(Self(path))
    }
    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        // `Drop`은 오류를 돌려줄 수 없다. 실패해도 panic하지 않는다.
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("정리 실패: {error}");
        }
    }
}

fn build_report(fail: bool, seen: &mut PathBuf) -> io::Result<u64> {
    let workspace = TempDir::create("report")?;
    *seen = workspace.path().to_path_buf();
    let file = workspace.path().join("data.csv");
    fs::write(&file, "a,1\nb,2\n")?;
    if fail {
        return Err(io::Error::other("변환 실패")); // 여기서 빠져나가도 지워진다.
    }
    Ok(fs::metadata(&file)?.len())
}

fn main() {
    for fail in [false, true] {
        let mut path = PathBuf::new();
        let result = build_report(fail, &mut path);
        println!("결과: {result:?}");
        println!("  폴더 남아 있음: {}", path.exists());
        assert!(!path.exists());
    }
}
