//! 강의용 실무 예제: 설정 마이그레이션. 중간에 실패하면 통째로 되돌린다.
//! 실행: cargo run -p memento --example memento-example
use std::collections::BTreeMap;

mod settings {
    use std::collections::BTreeMap;

    /// 내부를 볼 수 없는 저장점
    pub struct Snapshot(BTreeMap<String, String>);

    #[derive(Default)]
    pub struct Settings(BTreeMap<String, String>);

    impl Settings {
        pub fn set(&mut self, key: &str, value: &str) {
            self.0.insert(key.into(), value.into());
        }
        pub fn rename(&mut self, from: &str, to: &str) -> Result<(), String> {
            let value = self.0.remove(from).ok_or(format!("{from} 없음"))?;
            self.0.insert(to.into(), value);
            Ok(())
        }
        pub fn entries(&self) -> &BTreeMap<String, String> {
            &self.0
        }
        pub fn save(&self) -> Snapshot {
            Snapshot(self.0.clone())
        }
        pub fn restore(&mut self, snapshot: Snapshot) {
            self.0 = snapshot.0;
        }
    }
}

fn migrate(settings: &mut settings::Settings, steps: &[(&str, &str)]) -> Result<(), String> {
    let checkpoint = settings.save();
    for (from, to) in steps {
        if let Err(error) = settings.rename(from, to) {
            settings.restore(checkpoint);
            return Err(error);
        }
    }
    Ok(())
}

fn main() {
    let mut settings = settings::Settings::default();
    settings.set("db_host", "localhost");
    settings.set("db_port", "5432");
    let before: BTreeMap<_, _> = settings.entries().clone();

    let failed = migrate(
        &mut settings,
        &[("db_host", "database.host"), ("db_user", "database.user")],
    );
    println!("실패: {failed:?}");
    println!("복원됨: {:?}", settings.entries());
    assert_eq!(settings.entries(), &before);

    let ok = migrate(
        &mut settings,
        &[("db_host", "database.host"), ("db_port", "database.port")],
    );
    println!("성공: {ok:?} {:?}", settings.entries());
}
