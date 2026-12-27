//! 강의용 실무 예제: 가입 화면. 입력칸끼리 서로 모르고 화면이 규칙을 조정한다.
//! 실행: cargo run -p mediator --example mediator-example

#[derive(Debug)]
enum Change<'a> {
    Email(&'a str),
    Country(&'a str),
    AgreeTerms(bool),
}

#[derive(Default)]
struct Dialog {
    email: String,
    country: String,
    agreed: bool,
    phone_required: bool,
    can_submit: bool,
}

impl Dialog {
    /// 모든 상호작용 규칙이 여기에 모인다.
    fn notify(&mut self, change: Change<'_>) {
        match change {
            Change::Email(value) => self.email = value.into(),
            Change::Country(value) => {
                self.country = value.into();
                self.phone_required = value == "KR";
                self.agreed = false; // 나라가 바뀌면 약관이 달라진다.
            }
            Change::AgreeTerms(value) => self.agreed = value,
        }
        self.can_submit = self.email.contains('@') && !self.country.is_empty() && self.agreed;
    }
}

fn main() {
    let mut dialog = Dialog::default();
    for change in [
        Change::Email("kim@example.com"),
        Change::Country("US"),
        Change::AgreeTerms(true),
        Change::Country("KR"),
        Change::AgreeTerms(true),
    ] {
        let label = format!("{change:?}");
        dialog.notify(change);
        println!(
            "{label:<28} 전화필수={} 제출가능={}",
            dialog.phone_required, dialog.can_submit
        );
    }
    assert!(dialog.can_submit);
}
