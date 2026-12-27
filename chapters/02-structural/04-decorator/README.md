# 04. Decorator

> 같은 계약의 껍질을 겹쳐 기능을 더합니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
대상을 고치지 않고 기능을 조합합니다.

## 문제
호출마다 재시도와 로깅이 필요합니다. API 클라이언트마다 복사하면 정책을 바꿀 때 전부 고칩니다.

## 해결책
`Retry<A>`, `Logging<A>`가 `Api`를 구현하고 안쪽 `A`에 위임합니다.

## 구조

```mermaid
classDiagram
    class Api {
        <<trait>>
        +call(path)
    }
    Api <|.. Flaky
    Api <|.. Retry
    Api <|.. Logging
    Retry o-- Api : inner
    Logging o-- Api : inner
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 같은 횡단 기능(로깅·timeout·재시도)을 여러 구현에 붙이고 **조합이나 순서가 달라짐**

**권장** (리뷰에서 판단)
- 핵심 로직에 부가 코드가 섞여 테스트가 어려움

**쓰지 않음**
- 적용 대상이 하나: 함수 안에 작성
- 바깥과 다른 계약이 필요: Adapter/Facade

**코드로 강제하기**
- wrapper가 같은 trait을 구현
- 조합은 조립 지점 한 곳에서 함

## 구현 방법
1. 핵심 계약을 작게 정한다
2. wrapper가 같은 계약을 구현한다
3. 앞뒤 일을 하고 위임한다
4. 조립 순서를 한곳에서 정한다

## 장단점

**장점**
- 조합 자유
- 대상 코드 불변

**단점**
- 순서에 따라 동작이 달라짐
- 타입과 오류 메시지가 길어짐

## 다른 패턴과의 관계
- Proxy는 접근 제어
- Composite는 자식이 여럿
- 책임 연쇄는 중간에 끝낼 수 있음

참고: [Refactoring.Guru](https://refactoring.guru/ko/design-patterns/decorator)

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tower-layer의 Stack
`tower-layer-0.3.3/src/stack.rs:18`

```rust
impl<S, Inner, Outer> Layer<S> for Stack<Inner, Outer>
where
    Inner: Layer<S>,
    Outer: Layer<Inner::Service>,
{
    type Service = Outer::Service;
    fn layer(&self, service: S) -> Self::Service {
        let inner = self.inner.layer(service);
        self.outer.layer(inner)
    }
}
```

**왜 이렇게 만들었나**
- Layer 둘을 다시 Layer 하나로 만들어 몇 겹이든 쌓습니다.
- 안쪽을 먼저 감싸고 바깥을 감쌉니다. 순서가 타입에 남습니다.
- 상속이 없는 러스트에서 기능 추가는 같은 trait을 구현하는 wrapper로 합니다.

## 사례 2. tower의 Timeout
`tower-0.5.3/src/timeout/mod.rs:48`

```rust
impl<S, Request> Service<Request> for Timeout<S>
where
    S: Service<Request>,
    S::Error: Into<crate::BoxError>,
{
    type Response = S::Response;
    type Error = crate::BoxError;
    type Future = ResponseFuture<S::Future>;
    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        match self.inner.poll_ready(cx) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(r) => Poll::Ready(r.map_err(Into::into)),
        }
    }
    fn call(&mut self, request: Request) -> Self::Future {
        let response = self.inner.call(request);
        let sleep = tokio::time::sleep(self.timeout);
        ResponseFuture::new(response, sleep)
    }
}
```

**왜 이렇게 만들었나**
- `Service`를 감싼 것도 `Service`라 다른 미들웨어가 다시 감쌀 수 있습니다.
- `poll_ready`는 안쪽에 그대로 위임해 배압이 유지됩니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/api_middleware.rs`](examples/api_middleware.rs)

```sh
cargo run -p decorator --example decorator-example
```

| 볼 것 | 던질 질문 |
|---|---|
| 두 조합의 로그 건수 | 장애 분석에는 어느 쪽이 필요한가? |
| `Retry`가 모든 오류를 재시도 | 결제 API라면? |
| `Flaky` | 실제 서버 없이 무엇을 재현했나? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p decorator`로 라이브러리 계약을 확인합니다.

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
**같은 계약을 구현하는 껍질로 감싸 기능을 더한다.**

### 코넬 노트
#### Q. 구조는?
```rust
pub struct Logger<T: Service> { inner: T, events: Rc<RefCell<Vec<String>>> }
impl<T: Service> Service for Logger<T> { /* before → inner → after */ }
```
- `Logger<T>`도 `Service`이므로 `Logger<Logger<Uppercase>>`가 가능합니다.

#### Q. 실패해도 `after`가 기록되는가?
- 예. 결과를 `let result = ...`에 담고 기록한 뒤 반환합니다. 중간에 `?`를 쓰면 빠집니다.

#### Q. 왜 `Rc<RefCell<..>>`인가?
- 테스트가 로그를 함께 보려면 공유 소유가, `&self`에서 쓰려면 내부 가변성이 필요합니다.

### 요약
Decorator는 상속 없이 기능을 조합합니다. 조합 순서가 동작을 바꿉니다. 타입이 중첩되는 것이 대가입니다.

### 파인만식 설명
선물을 여러 겹 포장합니다. 겉에서 보면 여전히 "선물"입니다.

### 암기 카드
<details><summary>Q. Decorator와 Proxy의 차이?</summary>기능 추가 vs 접근 제어</details>
<details><summary>Q. 빈 입력의 로그는?</summary><code>before:</code>, <code>after:error</code></details>
