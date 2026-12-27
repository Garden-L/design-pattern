//! 강의용 실무 예제: 보고서 내보내기. 공통 작업 흐름은 그대로 두고 "무엇을 만들지"만 바꾼다.
//! 실행: cargo run -p factory-method --example factory-method-example

/// 제품 계약
trait Writer {
    fn row(&mut self, name: &str, amount: u32);
    fn finish(self: Box<Self>) -> String;
}

#[derive(Default)]
struct Csv(Vec<String>);
impl Writer for Csv {
    fn row(&mut self, name: &str, amount: u32) {
        self.0.push(format!("{name},{amount}"));
    }
    fn finish(self: Box<Self>) -> String {
        self.0.join("\n")
    }
}

#[derive(Default)]
struct Markdown(Vec<String>);
impl Writer for Markdown {
    fn row(&mut self, name: &str, amount: u32) {
        self.0.push(format!("| {name} | {amount} |"));
    }
    fn finish(self: Box<Self>) -> String {
        format!("| 항목 | 금액 |\n|---|---|\n{}", self.0.join("\n"))
    }
}

/// 창조자: `create_writer`가 팩토리 메서드, `export`는 모든 형식이 공유하는 흐름이다.
trait Exporter {
    fn create_writer(&self) -> Box<dyn Writer>;

    fn export(&self, rows: &[(&str, u32)]) -> String {
        let mut writer = self.create_writer();
        let mut total = 0;
        for (name, amount) in rows {
            writer.row(name, *amount);
            total += amount;
        }
        writer.row("합계", total);
        writer.finish()
    }
}

struct CsvExporter;
impl Exporter for CsvExporter {
    fn create_writer(&self) -> Box<dyn Writer> {
        Box::new(Csv::default())
    }
}

struct MarkdownExporter;
impl Exporter for MarkdownExporter {
    fn create_writer(&self) -> Box<dyn Writer> {
        Box::new(Markdown::default())
    }
}

fn main() {
    let rows = [("서버", 120), ("도메인", 15)];
    for exporter in [&CsvExporter as &dyn Exporter, &MarkdownExporter] {
        println!("{}\n", exporter.export(&rows));
    }
    assert!(CsvExporter.export(&rows).ends_with("합계,135"));
}
