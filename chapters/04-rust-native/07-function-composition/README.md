# 07. 함수 합성

> 작은 함수를 이어 흐름을 만듭니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
상태 없는 변환과 검사를 조합합니다.

## 문제
요청 검증이 큰 함수 하나면 규칙별 재사용과 테스트가 어렵습니다.

## 해결책
검증 함수를 값으로 모으거나 `and_then`으로 이어 첫 실패에서 멈춥니다.

## 구조

```mermaid
flowchart LR
    입력 --> 인증 --> 크기 --> 형식 --> 결과
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 단계를 **설정에 따라 조합**해야 함

**권장** (리뷰에서 판단)
- 작은 변환이 순서대로 이어지고 각각 테스트 대상

**쓰지 않음**
- 단계가 2개이고 고정: `?`로 순서대로 호출
- 단계 사이에 상태 공유가 많음

**코드로 강제하기**
- 입출력 타입을 맞춰 잘못된 순서를 컴파일 오류로 만듦

## 구현 방법
1. 같은 모양의 함수로 만든다
2. `Result`로 연결한다
3. 순서를 한곳에 둔다
4. 상태가 필요하면 클로저나 타입을 쓴다

## 장단점

**장점**
- 가볍고 테스트 쉬움

**단점**
- 클로저 타입이 복잡해짐
- 긴 체인은 디버깅이 어려움

## 다른 패턴과의 관계
- Strategy의 가장 가벼운 형태
- Decorator와 책임 연쇄의 함수형 표현

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tower의 MapRequest
`tower-0.5.3/src/util/map_request.rs:43`

```rust
impl<S, F, R1, R2> Service<R1> for MapRequest<S, F>
where
    S: Service<R2>,
    F: FnMut(R1) -> R2,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = S::Future;
    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), S::Error>> {
        self.inner.poll_ready(cx)
    }
    fn call(&mut self, request: R1) -> S::Future {
        self.inner.call((self.f)(request))
    }
```

**왜 이렇게 만들었나**
- 요청 변환 함수 `F`를 서비스 앞에 합성합니다. 결과도 `Service`입니다.
- 작은 변환을 위해 미들웨어 타입을 새로 만들지 않아도 됩니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/request_validation.rs`](examples/request_validation.rs)

```sh
cargo run -p function-composition --example function-composition-example
```

| 볼 것 | 던질 질문 |
|---|---|
| 첫 오류에서 중단 | 모든 오류를 모으려면? |
| `fn` 배열 | 상태가 필요한 규칙은? |
| 순서 | 비싼 검사는 어디에 두나? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p function-composition`로 라이브러리 계약을 확인합니다.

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
**작은 함수를 이어 큰 함수를 만든다. 실패하면 멈춘다.**

### 코넬 노트
#### Q. 단계는?
- `normalize: &str -> Result<u64, _>`, `positive: u64 -> Result<u64, _>`

#### Q. `compose`의 서명은 무엇을 말하는가?
- `A→B`와 `B→C`를 받아 `A→C`를 돌려줍니다. 오류 `E`는 같아야 합니다.

#### Q. 본문은?
```rust
move |input| first(input).and_then(&second)
```
- `move`로 두 함수를 소유합니다. `and_then`은 `Ok`일 때만 다음을 실행합니다.

#### Q. 반환 타입 `impl Fn`의 의미는?
- 클로저 타입은 이름이 없습니다. `impl Trait`으로 할당 없이 돌려줍니다.

### 요약
합성은 가장 가벼운 파이프라인입니다. 단계에 상태가 많아지면 trait 객체나 구조체로 옮깁니다.

### 파인만식 설명
조립 라인입니다. 불량이 나오면 다음 공정으로 보내지 않습니다.

### 암기 카드
<details><summary>Q. <code>" 0 "</code>의 결과?</summary><code>Err(NonPositive)</code></details>
<details><summary>Q. <code>&second</code>인 이유?</summary><code>Fn</code> 클로저를 여러 번 부를 수 있게 빌려 전달</details>
