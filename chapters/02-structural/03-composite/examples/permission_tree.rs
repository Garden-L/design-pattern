//! 강의용 실무 예제: 조직도의 비용 집계. 직원과 부서를 같은 방식으로 다룬다.
//! 실행: cargo run -p composite --example composite-example

trait Unit {
    fn cost(&self) -> u64;
    fn print(&self, depth: usize);
}

struct Employee {
    name: &'static str,
    salary: u64,
}
impl Unit for Employee {
    fn cost(&self) -> u64 {
        self.salary
    }
    fn print(&self, depth: usize) {
        println!(
            "{:indent$}{} {}",
            "",
            self.name,
            self.salary,
            indent = depth * 2
        );
    }
}

struct Department {
    name: &'static str,
    members: Vec<Box<dyn Unit>>,
}
impl Unit for Department {
    /// 자식이 직원인지 부서인지 묻지 않는다.
    fn cost(&self) -> u64 {
        self.members.iter().map(|member| member.cost()).sum()
    }
    fn print(&self, depth: usize) {
        println!(
            "{:indent$}{} (합계 {})",
            "",
            self.name,
            self.cost(),
            indent = depth * 2
        );
        for member in &self.members {
            member.print(depth + 1);
        }
    }
}

fn main() {
    let platform = Department {
        name: "플랫폼팀",
        members: vec![
            Box::new(Employee {
                name: "김",
                salary: 500,
            }),
            Box::new(Employee {
                name: "이",
                salary: 450,
            }),
        ],
    };
    let company = Department {
        name: "개발본부",
        members: vec![
            Box::new(platform),
            Box::new(Employee {
                name: "박",
                salary: 700,
            }),
        ],
    };
    company.print(0);
    assert_eq!(company.cost(), 1_650);
}
