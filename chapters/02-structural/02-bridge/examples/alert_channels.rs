//! 강의용 실무 예제: "알림 종류"와 "전송 채널"이 따로 늘어난다.
//! 실행: cargo run -p bridge --example bridge-example

/// 축 1: 어떻게 보내는가
trait Channel {
    fn deliver(&self, text: &str) -> String;
}
struct Email;
impl Channel for Email {
    fn deliver(&self, text: &str) -> String {
        format!("메일 <{text}>")
    }
}
struct Sms;
impl Channel for Sms {
    fn deliver(&self, text: &str) -> String {
        let short: String = text.chars().take(20).collect();
        format!("문자 <{short}>")
    }
}

/// 축 2: 무엇을 보내는가. 채널을 품고 위임한다.
struct Incident<C: Channel> {
    channel: C,
    service: &'static str,
}
impl<C: Channel> Incident<C> {
    fn notify(&self) -> String {
        self.channel.deliver(&format!(
            "[긴급] {} 장애 발생, 즉시 확인 바람",
            self.service
        ))
    }
}
struct Digest<C: Channel> {
    channel: C,
    count: u32,
}
impl<C: Channel> Digest<C> {
    fn notify(&self) -> String {
        self.channel
            .deliver(&format!("오늘의 알림 {}건", self.count))
    }
}

fn main() {
    // 타입 4개(종류 2 + 채널 2)로 조합 4가지를 만든다.
    println!(
        "{}",
        Incident {
            channel: Email,
            service: "결제"
        }
        .notify()
    );
    println!(
        "{}",
        Incident {
            channel: Sms,
            service: "결제"
        }
        .notify()
    );
    println!(
        "{}",
        Digest {
            channel: Email,
            count: 12
        }
        .notify()
    );
    println!(
        "{}",
        Digest {
            channel: Sms,
            count: 12
        }
        .notify()
    );
}
