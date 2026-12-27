# 04. Prototype

> 원본을 복제해 조금 바꿔 씁니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
구체 타입을 모르는 채로 기존 객체를 복제합니다.

## 문제
몬스터 설정은 복잡합니다. 생성할 때마다 다시 구성하면 느리고, `dyn Monster`는 `clone()`을 호출할 수 없습니다.

## 해결책
`clone_box`를 계약에 넣고, 이름으로 원본을 찾아 복제하는 등록소를 둡니다. 큰 불변 데이터는 `Arc`로 공유합니다.

## 구조

```mermaid
classDiagram
    class Monster {
        <<trait>>
        +clone_box() Monster
    }
    Spawner o-- Monster : 원형 보관
    Monster <|.. Orc
    Orc --> Model : Arc 공유
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 구체 타입을 모르는 객체(`dyn Trait`)를 복제해야 함

**권장** (리뷰에서 판단)
- 설정이 복잡한 기준 객체에서 조금씩 다른 사본을 만듦

**쓰지 않음**
- 구체 타입을 앎: `#[derive(Clone)]`
- 복제할 일이 없음
- 파일·소켓처럼 복제하면 뜻이 달라지는 자원

**코드로 강제하기**
- `clone_box`를 trait에 두어 구현을 요구

## 구현 방법
1. `Clone`을 구현한다
2. `dyn`으로 쓸 때만 `clone_box`를 계약에 둔다
3. 필드마다 깊은 복사와 공유를 정한다
4. 필요하면 원형 등록소를 둔다

## 장단점

**장점**
- 복잡한 초기화를 반복하지 않음
- 구체 타입에 의존하지 않음

**단점**
- `Rc`/`Arc` 필드는 공유되어 오해하기 쉬움
- `clone_box` 반복 코드

## 다른 패턴과의 관계
- 팩토리 대신 원형으로 생성할 수 있다
- Memento는 되돌리기 위한 복사, Prototype은 새로 쓰기 위한 복사

참고: [Refactoring.Guru](https://refactoring.guru/ko/design-patterns/prototype)

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. broadcast 수신자 복제
`tokio-1.54.1/src/sync/broadcast.rs:1424`

```rust
pub fn resubscribe(&self) -> Self {
    let shared = self.shared.clone();
    new_receiver(shared)
}
```

**왜 이렇게 만들었나**
- 수신 위치까지 그대로 복사하면 의미가 달라지므로 `Clone` 대신 이름 있는 메서드를 둡니다.
- "지금부터 받는 새 수신자"라는 뜻이 이름에 드러납니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/game_monster.rs`](examples/game_monster.rs)

```sh
cargo run -p prototype --example prototype-example
```

| 볼 것 | 던질 질문 |
|---|---|
| `first.hit(30)` 뒤의 `second` | 왜 영향을 받지 않는가? |
| `model: Arc<..>` | `Vec`였다면 메모리는? |
| `clone_box` | 왜 `Clone`을 supertrait으로 둘 수 없나? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p prototype`로 라이브러리 계약을 확인합니다.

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
**구체 타입을 모르는 채로 객체를 복제한다.**

### 코넬 노트
#### Q. `Box<dyn Prototype>`는 왜 `clone()`할 수 없는가?
- `Clone::clone`은 `Self`를 반환합니다. 크기를 모르는 `dyn`에서는 반환할 수 없어 `Clone`을 trait object 계약에 넣지 못합니다.

#### Q. 해법은?
```rust
fn clone_box(&self) -> Box<dyn Prototype>;
// 구현: Box::new(self.clone())
```
- 반환 타입을 `Box`로 고정해 크기 문제를 피합니다.

#### Q. 복제본은 원본과 독립인가?
- 예. `String`이 깊은 복사됩니다. `Rc`/`Arc` 필드였다면 **공유**됩니다.

### 핵심 용어
- **깊은 복사 / 공유 복사**: 데이터를 새로 만듦 / 참조 수만 늘림

### 요약
평소에는 `#[derive(Clone)]`이 Prototype 그 자체입니다. trait object를 복제해야 할 때만 `clone_box`라는 우회로가 필요합니다.

### 파인만식 설명
내용물을 몰라도 "이 서류 한 부 더 만들어 줘"라고 부탁할 수 있게, 서류마다 스스로 복사하는 법을 알려 둡니다.

### 암기 카드
<details><summary>Q. <code>dyn Trait</code>에 <code>Clone</code>을 요구할 수 없는 이유는?</summary><code>clone</code>이 <code>Self</code>를 반환해 object-safe하지 않음</details>
<details><summary>Q. <code>Arc</code> 필드를 clone하면?</summary>같은 데이터를 공유</details>
