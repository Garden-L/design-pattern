//! 강의용 실무 예제: 설정 읽기. 호출자가 실패 종류에 따라 다르게 대응한다.
//! 실행: cargo run -p error-design --example error-design-example
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    Missing(&'static str),
    Invalid {
        key: &'static str,
        source: ParseIntError,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(key) => write!(f, "{key} 설정이 없음"),
            Self::Invalid { key, .. } => write!(f, "{key} 값이 잘못됨"),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Invalid { source, .. } => Some(source),
            Self::Missing(_) => None,
        }
    }
}

fn port(text: &str) -> Result<u16, ConfigError> {
    let value = text
        .lines()
        .find_map(|line| line.strip_prefix("port="))
        .ok_or(ConfigError::Missing("port"))?;
    value.parse().map_err(|source| ConfigError::Invalid {
        key: "port",
        source,
    })
}

fn main() {
    for text in ["port=8080", "host=a", "port=abc"] {
        match port(text) {
            Ok(port) => println!("{text:<10} -> {port}"),
            // 없으면 기본값, 잘못됐으면 중단: 종류를 구분해야 가능하다.
            Err(ConfigError::Missing(_)) => println!("{text:<10} -> 기본값 80 사용"),
            Err(error) => {
                println!("{text:<10} -> 중단: {error}");
                if let Some(cause) = error.source() {
                    println!("{:<14}원인: {cause}", "");
                }
            }
        }
    }
}
