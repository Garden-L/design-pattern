//! 강의용 실무 예제: 인증하지 않은 연결로는 데이터를 읽을 수 없게 만든다.
//! 실행: cargo run -p typestate --example typestate-example
use std::marker::PhantomData;

struct Connected;
struct Authenticated;

struct Session<State> {
    peer: &'static str,
    log: Vec<String>,
    state: PhantomData<State>,
}

impl Session<Connected> {
    fn connect(peer: &'static str) -> Self {
        Self {
            peer,
            log: vec![format!("연결 {peer}")],
            state: PhantomData,
        }
    }
    /// 성공하면 타입이 바뀐다. 실패하면 원래 세션을 돌려준다.
    fn login(mut self, password: &str) -> Result<Session<Authenticated>, Self> {
        if password != "s3cret" {
            self.log.push("인증 실패".into());
            return Err(self);
        }
        self.log.push("인증 성공".into());
        Ok(Session {
            peer: self.peer,
            log: self.log,
            state: PhantomData,
        })
    }
}

impl Session<Authenticated> {
    /// 인증된 세션에만 존재하는 메서드
    fn query(&mut self, sql: &str) -> usize {
        self.log.push(format!("{}: {sql}", self.peer));
        self.log.len()
    }
}

fn main() {
    let session = Session::connect("db:5432");
    // session.query("select 1");  ← 컴파일되지 않는다.
    let session = match session.login("wrong") {
        Ok(session) => session,
        Err(session) => match session.login("s3cret") {
            Ok(session) => session,
            Err(_) => return,
        },
    };
    let mut session = session;
    let entries = session.query("select 1");
    println!("{}", session.log.join("\n"));
    assert_eq!(entries, 4);
}
