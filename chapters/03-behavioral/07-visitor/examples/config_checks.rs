//! 강의용 실무 예제: 배포 설정 트리에 검사를 계속 추가한다.
//! 실행: cargo run -p visitor --example visitor-example

enum Node {
    Service {
        name: &'static str,
        replicas: u32,
        memory_mb: u32,
    },
    Group(Vec<Node>),
}

trait Visitor {
    fn service(&mut self, name: &str, replicas: u32, memory_mb: u32);
}

impl Node {
    /// 순회는 한 곳에만 있다.
    fn accept(&self, visitor: &mut impl Visitor) {
        match self {
            Node::Service {
                name,
                replicas,
                memory_mb,
            } => {
                visitor.service(name, *replicas, *memory_mb);
            }
            Node::Group(children) => {
                for child in children {
                    child.accept(visitor);
                }
            }
        }
    }
}

#[derive(Default)]
struct TotalMemory(u32);
impl Visitor for TotalMemory {
    fn service(&mut self, _: &str, replicas: u32, memory_mb: u32) {
        self.0 += replicas * memory_mb;
    }
}
#[derive(Default)]
struct Risks(Vec<String>);
impl Visitor for Risks {
    fn service(&mut self, name: &str, replicas: u32, _: u32) {
        if replicas < 2 {
            self.0.push(format!("{name}: 이중화 없음"));
        }
    }
}

fn main() {
    let cluster = Node::Group(vec![
        Node::Service {
            name: "api",
            replicas: 3,
            memory_mb: 512,
        },
        Node::Group(vec![Node::Service {
            name: "batch",
            replicas: 1,
            memory_mb: 2_048,
        }]),
    ]);
    let mut memory = TotalMemory::default();
    cluster.accept(&mut memory);
    let mut risks = Risks::default();
    cluster.accept(&mut risks);
    println!("총 메모리 {} MB", memory.0);
    println!("위험 {:?}", risks.0);
    assert_eq!(memory.0, 3_584);
}
