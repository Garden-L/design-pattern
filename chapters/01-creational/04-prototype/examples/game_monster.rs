//! 강의용 실무 예제: 게임 몬스터 생성. 설정이 복잡한 원본을 복제해 조금씩 바꾼다.
//! 실행: cargo run -p prototype --example prototype-example
use std::collections::HashMap;
use std::sync::Arc;

/// `dyn` 객체를 복제하려면 `clone_box`가 필요하다.
trait Monster {
    fn clone_box(&self) -> Box<dyn Monster>;
    fn place(&mut self, x: i32);
    fn hit(&mut self, damage: u32);
    fn describe(&self) -> String;
}

#[derive(Clone)]
struct Orc {
    hp: u32,
    x: i32,
    skills: Vec<String>,
    /// 큰 불변 데이터는 복제하지 않고 공유한다.
    model: Arc<Vec<u8>>,
}
impl Monster for Orc {
    fn clone_box(&self) -> Box<dyn Monster> {
        Box::new(self.clone())
    }
    fn place(&mut self, x: i32) {
        self.x = x;
    }
    fn hit(&mut self, damage: u32) {
        self.hp = self.hp.saturating_sub(damage);
    }
    fn describe(&self) -> String {
        format!(
            "오크 hp={} x={} 기술={:?} 모델 공유 {}곳",
            self.hp,
            self.x,
            self.skills,
            Arc::strong_count(&self.model)
        )
    }
}

/// 원형 등록소: 이름으로 원본을 찾아 복제한다.
#[derive(Default)]
struct Spawner(HashMap<&'static str, Box<dyn Monster>>);
impl Spawner {
    fn spawn(&self, kind: &str, x: i32) -> Option<Box<dyn Monster>> {
        let mut monster = self.0.get(kind)?.clone_box();
        monster.place(x);
        Some(monster)
    }
}

fn main() {
    let mut spawner = Spawner::default();
    spawner.0.insert(
        "orc",
        Box::new(Orc {
            hp: 100,
            x: 0,
            skills: vec!["돌진".into()],
            model: Arc::new(vec![0; 1024 * 1024]),
        }),
    );

    if let (Some(mut first), Some(second)) = (spawner.spawn("orc", 10), spawner.spawn("orc", 20)) {
        first.hit(30);
        println!("{}", first.describe());
        println!("{}", second.describe()); // hp는 영향을 받지 않는다
    }
    println!("없는 종류: {}", spawner.spawn("dragon", 0).is_none());
}
