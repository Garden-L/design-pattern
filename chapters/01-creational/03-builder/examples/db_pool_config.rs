//! 강의용 실무 예제: DB 연결 풀 설정.
//!
//! 실행: cargo run -p builder --example builder-example
//! 실제 DB에는 연결하지 않는다. 설정을 만들고 검증하는 과정만 보여 준다.

use std::time::Duration;

// ── 1. 문제: 긴 생성자 ────────────────────────────────────────────
// `new(url, 10, 2, 30, None, true)` 처럼 쓰게 되면
// - 10과 2 중 무엇이 최대이고 최소인지 호출부에서 알 수 없고,
// - 두 값을 바꿔 넣어도 컴파일되며,
// - 옵션을 하나 추가하면 모든 호출자를 고쳐야 한다.

// ── 2. 완성품: 필드가 비공개라서 Builder 말고는 만들 수 없다 ──────
#[derive(Debug)]
pub struct PoolConfig {
    url: String,
    max_connections: u32,
    min_idle: u32,
    timeout: Duration,
    application_name: Option<String>,
}

impl PoolConfig {
    /// 필수값은 시작 인자로 받는다. 빠뜨리면 컴파일되지 않는다.
    pub fn builder(url: impl Into<String>) -> PoolConfigBuilder {
        PoolConfigBuilder {
            url: url.into(),
            max_connections: 10,
            min_idle: 0,
            timeout: Duration::from_secs(30),
            application_name: None,
        }
    }

    pub fn summary(&self) -> String {
        format!(
            "{} (연결 {}..={}, 대기 {}초, 이름 {})",
            self.url,
            self.min_idle,
            self.max_connections,
            self.timeout.as_secs(),
            self.application_name.as_deref().unwrap_or("-"),
        )
    }
}

// ── 3. 실패 이유를 호출자가 구분할 수 있게 한다 ───────────────────
#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    EmptyUrl,
    ZeroConnections,
    MinExceedsMax { min: u32, max: u32 },
}

// ── 4. Builder: 선택값만 이름 붙은 메서드로 ───────────────────────
#[derive(Debug, Clone)]
#[must_use = "build()를 호출해야 설정이 만들어진다"]
pub struct PoolConfigBuilder {
    url: String,
    max_connections: u32,
    min_idle: u32,
    timeout: Duration,
    application_name: Option<String>,
}

impl PoolConfigBuilder {
    pub fn max_connections(mut self, value: u32) -> Self {
        self.max_connections = value;
        self
    }

    pub fn min_idle(mut self, value: u32) -> Self {
        self.min_idle = value;
        self
    }

    pub fn timeout(mut self, value: Duration) -> Self {
        self.timeout = value;
        self
    }

    pub fn application_name(mut self, value: impl Into<String>) -> Self {
        self.application_name = Some(value.into());
        self
    }

    /// 여러 필드에 걸친 규칙은 모든 값이 모인 여기에서 검사한다.
    /// setter에서 검사하면 호출 순서에 따라 결과가 달라진다.
    pub fn build(self) -> Result<PoolConfig, ConfigError> {
        if self.url.trim().is_empty() {
            return Err(ConfigError::EmptyUrl);
        }
        if self.max_connections == 0 {
            return Err(ConfigError::ZeroConnections);
        }
        if self.min_idle > self.max_connections {
            return Err(ConfigError::MinExceedsMax {
                min: self.min_idle,
                max: self.max_connections,
            });
        }
        Ok(PoolConfig {
            url: self.url,
            max_connections: self.max_connections,
            min_idle: self.min_idle,
            timeout: self.timeout,
            application_name: self.application_name,
        })
    }
}

// ── 5. Director 역할: 자주 쓰는 조합에 이름을 붙인다 ─────────────
fn batch_job(url: &str) -> PoolConfigBuilder {
    PoolConfig::builder(url)
        .max_connections(2)
        .timeout(Duration::from_secs(300))
}

fn main() -> Result<(), ConfigError> {
    // 장면 1: 기본값이면 충분하다
    let simple = PoolConfig::builder("postgres://localhost/app").build()?;
    println!("기본값   : {}", simple.summary());

    // 장면 2: 필요한 것만, 순서에 상관없이
    let api = PoolConfig::builder("postgres://db/app")
        .min_idle(5) // max보다 먼저 정해도 된다
        .max_connections(50)
        .application_name("api")
        .build()?;
    println!("API 서버 : {}", api.summary());

    // 장면 3: 조건부 설정. `self` 방식이라 다시 대입한다
    let debug = true;
    let mut builder = batch_job("postgres://db/report");
    if debug {
        builder = builder.application_name("report-debug");
    }
    println!("배치     : {}", builder.build()?.summary());

    // 장면 4: 잘못된 조합은 만들어지지 않는다
    let error = PoolConfig::builder("postgres://db/app")
        .max_connections(5)
        .min_idle(10)
        .build()
        .unwrap_err();
    println!("거절     : {error:?}");
    assert_eq!(error, ConfigError::MinExceedsMax { min: 10, max: 5 });

    Ok(())
}
