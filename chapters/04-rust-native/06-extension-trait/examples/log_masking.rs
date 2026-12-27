//! 강의용 실무 예제: 로그에 개인정보가 남지 않게 문자열에 메서드를 더한다.
//! 실행: cargo run -p extension-trait --example extension-trait-example

trait Masked {
    fn mask_email(&self) -> String;
    fn mask_tail(&self, visible: usize) -> String;
}

/// 표준 타입 `str`에 직접 메서드를 추가할 수 없어 trait을 쓴다.
impl Masked for str {
    fn mask_email(&self) -> String {
        match self.split_once('@') {
            Some((name, host)) => format!("{}***@{host}", name.chars().take(1).collect::<String>()),
            None => "***".into(),
        }
    }
    fn mask_tail(&self, visible: usize) -> String {
        let count = self.chars().count();
        self.chars()
            .enumerate()
            .map(|(i, c)| if i + visible < count { '*' } else { c })
            .collect()
    }
}

/// 반복자 전체에도 확장할 수 있다.
trait JoinMasked: Iterator<Item = String> + Sized {
    fn to_log_line(self) -> String {
        self.collect::<Vec<_>>().join(" ")
    }
}
impl<I: Iterator<Item = String>> JoinMasked for I {}

fn main() {
    let email = "kim@example.com".mask_email();
    let card = "1234567812345678".mask_tail(4);
    let line = [email.clone(), card.clone()].into_iter().to_log_line();
    println!("{line}");
    assert_eq!(email, "k***@example.com");
    assert_eq!(card, "************5678");
}
