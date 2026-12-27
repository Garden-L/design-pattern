//! 강의용 실무 예제: 편집기의 실행 취소와 다시 실행.
//! 실행: cargo run -p command --example command-example

trait Command {
    fn apply(&mut self, text: &mut String);
    fn undo(&mut self, text: &mut String);
}

struct Append(String);
impl Command for Append {
    fn apply(&mut self, text: &mut String) {
        text.push_str(&self.0);
    }
    fn undo(&mut self, text: &mut String) {
        text.truncate(text.len() - self.0.len());
    }
}
/// 되돌리려면 지운 내용을 명령이 기억해야 한다.
#[derive(Default)]
struct Clear(String);
impl Command for Clear {
    fn apply(&mut self, text: &mut String) {
        self.0 = std::mem::take(text);
    }
    fn undo(&mut self, text: &mut String) {
        *text = std::mem::take(&mut self.0);
    }
}

#[derive(Default)]
struct Editor {
    text: String,
    done: Vec<Box<dyn Command>>,
    undone: Vec<Box<dyn Command>>,
}
impl Editor {
    fn run(&mut self, mut command: impl Command + 'static) {
        command.apply(&mut self.text);
        self.done.push(Box::new(command));
        self.undone.clear(); // 새 작업을 하면 redo 이력은 버린다.
    }
    fn undo(&mut self) {
        if let Some(mut command) = self.done.pop() {
            command.undo(&mut self.text);
            self.undone.push(command);
        }
    }
    fn redo(&mut self) {
        if let Some(mut command) = self.undone.pop() {
            command.apply(&mut self.text);
            self.done.push(command);
        }
    }
}

fn main() {
    let mut editor = Editor::default();
    editor.run(Append("안녕".into()));
    editor.run(Append(", 러스트".into()));
    println!("입력   : {:?}", editor.text);
    editor.run(Clear::default());
    println!("전체삭제: {:?}", editor.text);
    editor.undo();
    println!("취소   : {:?}", editor.text);
    editor.undo();
    println!("취소   : {:?}", editor.text);
    editor.redo();
    println!("다시실행: {:?}", editor.text);
    assert_eq!(editor.text, "안녕, 러스트");
}
