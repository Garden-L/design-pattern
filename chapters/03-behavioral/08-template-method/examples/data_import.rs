//! 강의용 실무 예제: 데이터 가져오기. "검증 → 변환 → 저장" 순서는 바꿀 수 없다.
//! 실행: cargo run -p template-method --example template-method-example

/// 구현자는 형식마다 다른 부분만 쓴다.
trait Format {
    fn parse(&self, line: &str) -> Option<(String, u32)>;
}

struct Csv;
impl Format for Csv {
    fn parse(&self, line: &str) -> Option<(String, u32)> {
        let (name, score) = line.split_once(',')?;
        Some((name.trim().into(), score.trim().parse().ok()?))
    }
}
struct KeyValue;
impl Format for KeyValue {
    fn parse(&self, line: &str) -> Option<(String, u32)> {
        let (name, score) = line.split_once('=')?;
        Some((name.into(), score.parse().ok()?))
    }
}

/// 뼈대를 자유 함수에 두면 구현자가 순서를 덮어쓸 수 없다.
fn import(format: &impl Format, input: &str) -> (Vec<(String, u32)>, Vec<usize>) {
    let mut saved = Vec::new();
    let mut rejected = Vec::new();
    for (index, line) in input.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        match format.parse(line) {
            Some((name, score)) if score <= 100 => saved.push((name, score)),
            _ => rejected.push(index + 1),
        }
    }
    (saved, rejected)
}

fn main() {
    println!("CSV: {:?}", import(&Csv, "kim, 90\n\nlee, 300\npark, x"));
    println!("KV : {:?}", import(&KeyValue, "choi=77\nbad"));
    assert_eq!(import(&Csv, "a,101").1, vec![1]);
}
