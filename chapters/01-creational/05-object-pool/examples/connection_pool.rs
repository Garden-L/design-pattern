//! 강의용 실무 예제: 개수 제한이 있는 DB 연결을 여러 스레드가 빌려 쓴다.
//! 실행: cargo run -p object-pool --example object-pool-example
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

struct Connection {
    id: u32,
    queries: u32,
}

struct Pool {
    idle: Mutex<Vec<Connection>>,
    returned: Condvar,
}

impl Pool {
    fn new(size: u32) -> Arc<Self> {
        let idle = (1..=size).map(|id| Connection { id, queries: 0 }).collect();
        Arc::new(Self {
            idle: Mutex::new(idle),
            returned: Condvar::new(),
        })
    }

    /// 남은 연결이 없으면 반납될 때까지 기다린다.
    fn acquire(self: &Arc<Self>) -> Lease {
        let mut idle = self.idle.lock().expect("pool lock");
        loop {
            if let Some(connection) = idle.pop() {
                return Lease {
                    pool: Arc::clone(self),
                    connection: Some(connection),
                };
            }
            idle = self.returned.wait(idle).expect("pool lock");
        }
    }
}

struct Lease {
    pool: Arc<Pool>,
    connection: Option<Connection>,
}

impl Lease {
    fn query(&mut self) -> u32 {
        let connection = self.connection.as_mut().expect("대여 중");
        connection.queries += 1;
        connection.id
    }
}

/// 반납은 `Drop`이 보장한다. `?`나 panic으로 빠져나가도 돌아온다.
impl Drop for Lease {
    fn drop(&mut self) {
        if let Some(connection) = self.connection.take() {
            self.pool.idle.lock().expect("pool lock").push(connection);
            self.pool.returned.notify_one();
        }
    }
}

fn main() {
    let pool = Pool::new(2);
    thread::scope(|scope| {
        for request in 1..=5 {
            let pool = &pool;
            scope.spawn(move || {
                let mut lease = pool.acquire();
                println!("요청 {request} -> 연결 {}", lease.query());
            });
        }
    });
    let idle = pool.idle.lock().expect("pool lock");
    let total: u32 = idle.iter().map(|connection| connection.queries).sum();
    println!("반납된 연결 {}개, 총 질의 {total}회", idle.len());
    assert_eq!((idle.len(), total), (2, 5));
}
