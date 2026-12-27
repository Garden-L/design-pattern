//! 강의용 실무 예제: 클라우드 공급자. 저장소와 큐는 같은 공급자 것끼리만 써야 한다.
//! 실행: cargo run -p abstract-factory --example abstract-factory-example

trait Storage {
    fn put(&self, key: &str) -> String;
}
trait Queue {
    fn publish(&self, uri: &str) -> String;
}

/// 제품군을 만드는 팩토리. 연관 타입이 짝을 컴파일 타임에 고정한다.
trait Cloud {
    type Storage: Storage;
    type Queue: Queue;
    fn storage(&self) -> Self::Storage;
    fn queue(&self) -> Self::Queue;
}

struct S3;
impl Storage for S3 {
    fn put(&self, key: &str) -> String {
        format!("s3://bucket/{key}")
    }
}
struct Sqs;
impl Queue for Sqs {
    fn publish(&self, uri: &str) -> String {
        format!("SQS <- {uri}")
    }
}
struct Aws;
impl Cloud for Aws {
    type Storage = S3;
    type Queue = Sqs;
    fn storage(&self) -> S3 {
        S3
    }
    fn queue(&self) -> Sqs {
        Sqs
    }
}

/// 테스트용 제품군. 운영 자원 없이 같은 흐름을 검증한다.
struct MemoryStorage;
impl Storage for MemoryStorage {
    fn put(&self, key: &str) -> String {
        format!("mem://{key}")
    }
}
struct MemoryQueue;
impl Queue for MemoryQueue {
    fn publish(&self, uri: &str) -> String {
        format!("memory-queue <- {uri}")
    }
}
struct InMemory;
impl Cloud for InMemory {
    type Storage = MemoryStorage;
    type Queue = MemoryQueue;
    fn storage(&self) -> MemoryStorage {
        MemoryStorage
    }
    fn queue(&self) -> MemoryQueue {
        MemoryQueue
    }
}

/// 업무 로직은 공급자를 모른다.
fn upload<C: Cloud>(cloud: &C, key: &str) -> String {
    let uri = cloud.storage().put(key);
    cloud.queue().publish(&uri)
}

fn main() {
    println!("운영  : {}", upload(&Aws, "invoice.pdf"));
    println!("테스트: {}", upload(&InMemory, "invoice.pdf"));
    assert_eq!(upload(&InMemory, "a"), "memory-queue <- mem://a");
}
