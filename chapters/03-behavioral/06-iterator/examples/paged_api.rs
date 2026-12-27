//! 강의용 실무 예제: 페이지로 나뉜 API를 하나의 순회로 감춘다.
//! 실행: cargo run -p iterator --example iterator-example
use std::cell::Cell;

struct Server {
    users: Vec<String>,
    requests: Cell<u32>,
}
impl Server {
    fn page(&self, number: usize) -> Vec<String> {
        self.requests.set(self.requests.get() + 1);
        self.users
            .chunks(3)
            .nth(number)
            .map(<[String]>::to_vec)
            .unwrap_or_default()
    }
}

/// 필요할 때만 다음 페이지를 가져온다.
struct Users<'a> {
    server: &'a Server,
    next_page: usize,
    buffer: std::vec::IntoIter<String>,
}
impl Iterator for Users<'_> {
    type Item = String;
    fn next(&mut self) -> Option<String> {
        if let Some(user) = self.buffer.next() {
            return Some(user);
        }
        self.buffer = self.server.page(self.next_page).into_iter();
        self.next_page += 1;
        self.buffer.next()
    }
}

fn users(server: &Server) -> Users<'_> {
    Users {
        server,
        next_page: 0,
        buffer: Vec::new().into_iter(),
    }
}

fn main() {
    let server = Server {
        users: (1..=10).map(|i| format!("user{i}")).collect(),
        requests: Cell::new(0),
    };
    let first: Vec<_> = users(&server).take(2).collect();
    println!("앞 2명 {first:?}, 요청 {}회", server.requests.get());

    server.requests.set(0);
    let ones = users(&server).filter(|name| name.ends_with('1')).count();
    println!(
        "끝자리 1: {ones}명, 전체 순회 요청 {}회",
        server.requests.get()
    );
    assert_eq!(ones, 1);
}
