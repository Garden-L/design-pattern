# 02. Observer

> 발행자는 구독자를 모른 채 알립니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
상태 변화에 관심 있는 여러 대상에게 자동으로 알립니다.

## 문제
주문 결제 후 메일·적립·분석을 직접 호출하면 후속 작업이 늘 때마다 주문 코드를 고칩니다.

## 해결책
`Publisher`가 채널 목록에 사건을 보내고, 구독자는 각자 받아 처리합니다. 끊긴 구독자는 제거합니다.

## 구조

```mermaid
classDiagram
    Publisher o-- Subscriber : 채널
    Publisher ..> OrderEvent : 발행
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 발행자가 구독자를 **알 수 없어야** 함(플러그인, 런타임 등록)

**권장** (리뷰에서 판단)
- 수신자가 2곳 이상이고 늘어남

**쓰지 않음**
- 수신자가 고정된 하나: 직접 호출
- 처리 성공을 발행자가 확인해야 함

**코드로 강제하기**
- 구독 API만 공개
- 해지 수단(ID)을 함께 제공

## 구현 방법
1. 사건 타입을 정의한다
2. 구독 메서드를 만든다
3. 발행 시 모두에게 복사해 보낸다
4. 끊김과 느린 구독자 정책을 정한다

## 장단점

**장점**
- 발행자 불변
- 구독자 추가 자유

**단점**
- 흐름 추적이 어려움
- 전달 보장과 순서를 따로 설계해야 함

## 다른 패턴과의 관계
- Mediator는 조정하고 Observer는 알리기만 한다
- Channel pipeline은 단계가 정해짐

참고: [Refactoring.Guru](https://refactoring.guru/ko/design-patterns/observer)

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tokio broadcast 구독
`tokio-1.54.1/src/sync/broadcast.rs:721`

```rust
pub fn subscribe(&self) -> Receiver<T> {
    let shared = self.shared.clone();
    new_receiver(shared)
}
```

**왜 이렇게 만들었나**
- 구독은 언제든 늘릴 수 있고 구독 이후의 메시지를 받습니다.
- 고정 크기 버퍼라 느린 수신자는 `Lagged` 오류를 받습니다. 발행자가 느려지지 않는 선택입니다.

## 사례 2. tokio watch 변경 대기
`tokio-1.54.1/src/sync/watch.rs:836`

```rust
pub async fn changed(&mut self) -> Result<(), error::RecvError> {
    cooperative(changed_impl(&self.shared, &mut self.version)).await
}
```

**왜 이렇게 만들었나**
- 설정·종료 신호처럼 **최신 값만** 필요한 경우입니다. 중간 값은 건너뜁니다.
- 어떤 값을 잃어도 되는지에 따라 채널 종류를 고릅니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/order_events.rs`](examples/order_events.rs)

```sh
cargo run -p observer --example observer-example
```

| 볼 것 | 던질 질문 |
|---|---|
| 구독자를 drop한 뒤 | 목록은 언제 줄어드나? |
| 사건 `clone` | 큰 데이터라면? |
| 처리되지 않는 큐 | 느린 구독자가 메모리를 어떻게 하나? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p observer`로 라이브러리 계약을 확인합니다.

## 강의 진행안 (50분)

| 시간 | 활동 |
|---|---|
| 10분 | 1부의 문제를 제시하고 학생이 먼저 해법을 말하기 |
| 10분 | 해결책과 구조, 도입 판단 기준 |
| 15분 | 강의 예제 실행과 질문 |
| 10분 | 2부 오픈소스 한 사례 |
| 5분 | 암기 카드 |

## 복습 노트: `src/lib.rs`

### 한 줄 핵심
**발행자는 누가 듣는지 모른 채 알린다.**

### 코넬 노트
#### Q. `EventBus`의 구성은?
- `subscribe` → ID 반환, `unsubscribe(id)`, `publish(event)`
- `subscribers: RefCell<Vec<(SubscriptionId, Callback)>>`, `Callback = Rc<dyn Fn(&Event)>`

#### Q. `publish`는 왜 목록을 먼저 복사하는가?
```rust
let callbacks: Vec<_> = self.subscribers.borrow().iter().map(|(_, c)| Rc::clone(c)).collect();
for callback in callbacks { callback(&event); }
```
- 콜백 안에서 `subscribe`하면 `borrow_mut`이 필요합니다. 빌림을 유지한 채 호출하면 **panic**입니다.
- 변경은 **다음** 발행부터 적용됩니다.

#### Q. 메모리 누수 위험은?
- 콜백이 bus를 `Rc`로 잡으면 순환이 생깁니다. 소스 주석은 `Weak`를 권합니다.

### 요약
Observer는 발행자와 구독자를 분리합니다. 러스트에서는 콜백의 소유권, 재진입, 순환 참조를 설계해야 합니다. 이 구현은 동기·단일 스레드입니다.

### 파인만식 설명
구독 명단을 사진 찍어 두고 그 사진대로 배달합니다. 배달 중에 가입한 사람은 다음 호부터 받습니다.

### 암기 카드
<details><summary>Q. 전달 순서는?</summary>구독 순서</details>
<details><summary>Q. 콜백 panic은?</summary>전파되어 뒤 콜백은 실행되지 않음</details>
