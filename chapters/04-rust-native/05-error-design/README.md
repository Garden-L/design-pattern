# 05. 오류 설계

> 호출자가 다르게 대응해야 하는 실패를 구분합니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
실패를 값으로 표현해 복구 판단에 필요한 정보를 남깁니다.

## 문제
모든 실패가 `String`이면 "파일 없음"과 "값이 잘못됨"을 구분해 대응할 수 없습니다.

## 해결책
오류 enum에 원인과 위치를 담고 `source`를 보존합니다.

## 구조

```mermaid
classDiagram
    ConfigError <|-- Read
    ConfigError <|-- MissingKey
    ConfigError <|-- Invalid
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 호출자가 **실패 종류에 따라 다르게 대응**해야 함
- 공개 라이브러리 API

**권장** (리뷰에서 판단)
- 원인 추적이 필요함

**쓰지 않음**
- 바이너리 최상위에서 출력하고 끝남: `anyhow` 같은 통합 오류

**코드로 강제하기**
- `Error`와 `source` 구현
- 라이브러리에서 `unwrap` 금지(clippy `unwrap_used`)

## 구현 방법
1. 호출자의 대응별로 변형을 나눈다
2. 맥락(키·경로)을 담는다
3. `Display`와 `Error`를 구현한다
4. 원인을 `source`로 연결한다

## 장단점

**장점**
- 분기 가능
- 진단이 쉬움

**단점**
- 코드 증가
- 공개 enum은 변형 추가가 호환성 문제

## 다른 패턴과의 관계
- Adapter에서 외부 오류를 번역
- 앱 경계에서는 `anyhow` 류로 묶기도 함

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tokio의 TrySendError
`tokio-1.54.1/src/sync/mpsc/error.rs:28`

```rust
pub enum TrySendError<T> {
    Full(T),
    Closed(T),
}
```

**왜 이렇게 만들었나**
- 가득 참은 다시 시도할 수 있고 닫힘은 불가능합니다. 대응이 달라 변형을 나눕니다.
- 보내지 못한 값을 돌려줘 호출자가 잃지 않습니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/config_loader.rs`](examples/config_loader.rs)

```sh
cargo run -p error-design --example error-design-example
```

| 볼 것 | 던질 질문 |
|---|---|
| `?`와 `From` | 맥락이 사라지지 않는가? |
| 오류 메시지 | 비밀 값이 들어갈 수 있나? |
| `panic` | 언제 적절한가? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p error-design`로 라이브러리 계약을 확인합니다.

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
**호출자가 구분할 수 있게 분류하고, 원인은 보존한다.**

### 코넬 노트
#### Q. variant는 무엇을 나타내는가?
- `MissingCount`(입력 없음), `Parse(ParseIntError)`, `Io(io::Error)`

#### Q. `Display`와 `source()`의 분담은?
- `Display`: 이 층의 설명("invalid count")
- `source()`: 아래 원인. 로그에서 사슬로 출력합니다.

#### Q. `From` 구현이 주는 것은?
```rust
Ok(input.parse()?)   // ParseIntError가 AppError::Parse로 자동 변환
```

#### Q. `From`의 한계는?
- 같은 원인 타입이 두 상황에서 나오면 구분할 수 없습니다. 그때는 `map_err`로 명시합니다.

### 요약
에러는 API의 일부입니다. 호출자의 대응이 다르면 variant를 나눕니다.

### 파인만식 설명
"고장"이라고만 하지 않고 "전원 문제, 원인: 퓨즈"라고 말합니다.

### 암기 카드
<details><summary>Q. <code>parse_count("")</code>?</summary><code>MissingCount</code></details>
<details><summary>Q. <code>MissingCount</code>의 <code>source()</code>?</summary><code>None</code></details>
