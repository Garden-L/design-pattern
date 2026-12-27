//! 강의용 실무 예제: 가입 요청 검증 단계를 조합한다.
//! 실행: cargo run -p function-composition --example function-composition-example

#[derive(Debug, PartialEq, Eq)]
enum Invalid {
    Empty,
    TooShort,
    Reserved,
}

fn trim(input: String) -> Result<String, Invalid> {
    let trimmed = input.trim().to_lowercase();
    if trimmed.is_empty() {
        Err(Invalid::Empty)
    } else {
        Ok(trimmed)
    }
}

/// 설정값을 받아 검증 함수를 만든다.
fn min_length(min: usize) -> impl Fn(String) -> Result<String, Invalid> {
    move |input| {
        if input.chars().count() < min {
            Err(Invalid::TooShort)
        } else {
            Ok(input)
        }
    }
}

fn not_reserved(input: String) -> Result<String, Invalid> {
    if input == "admin" {
        Err(Invalid::Reserved)
    } else {
        Ok(input)
    }
}

fn then<A, B, C, E>(
    first: impl Fn(A) -> Result<B, E>,
    second: impl Fn(B) -> Result<C, E>,
) -> impl Fn(A) -> Result<C, E> {
    move |input| second(first(input)?)
}

fn main() {
    let validate = then(then(trim, min_length(3)), not_reserved);
    for name in ["  Kim123 ", " ", "ab", "ADMIN"] {
        println!("{name:?} -> {:?}", validate(name.to_string()));
    }
    assert_eq!(validate("ADMIN".into()), Err(Invalid::Reserved));
}
