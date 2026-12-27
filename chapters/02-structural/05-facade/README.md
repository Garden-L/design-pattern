# 05. Facade

> 복잡한 절차에 단순한 입구를 둡니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
하위 시스템의 올바른 사용 순서를 한곳에 모읍니다.

## 문제
재고 예약 → 결제 → 실패 시 예약 해제를 호출자마다 작성하면 누군가는 해제를 빠뜨립니다.

## 해결책
`Checkout::place` 하나가 순서와 보상을 책임집니다.

## 구조

```mermaid
sequenceDiagram
    호출자->>Checkout: place()
    Checkout->>Inventory: reserve
    Checkout->>Payment: charge
    alt 결제 실패
        Checkout->>Inventory: release
    end
    Checkout-->>호출자: Result
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- **순서를 틀리면 데이터가 깨지는** 절차를 여러 호출자가 수행함

**권장** (리뷰에서 판단)
- 호출자가 내부 부품 3개 이상을 알아야 함

**쓰지 않음**
- 호출자가 하나
- 단순 위임만 하는 껍데기
- 호출자마다 순서가 달라야 함

**코드로 강제하기**
- 하위 부품을 모듈 비공개로 두고 facade만 `pub`

## 구현 방법
1. 호출자가 반복하는 절차를 찾는다
2. 하나의 메서드로 모은다
3. 실패 시 되돌릴 일을 정한다
4. 하위 부품의 노출을 줄인다

## 장단점

**장점**
- 순서 실수 방지
- 결합 감소

**단점**
- 비대해지기 쉬움
- 세밀한 제어가 필요하면 우회

## 다른 패턴과의 관계
- Adapter는 호환, Facade는 단순화
- Mediator는 양방향 조정

참고: [Refactoring.Guru](https://refactoring.guru/ko/design-patterns/facade)

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. axum::serve
`axum-0.8.9/src/serve/mod.rs:97`

```rust
pub fn serve<L, M, S>(listener: L, make_service: M) -> Serve<L, M, S>
where
    L: Listener,
    M: for<'a> Service<IncomingStream<'a, L>, Error = Infallible, Response = S>,
    S: Service<Request, Response = Response, Error = Infallible> + Clone + Send + 'static,
    S::Future: Send,
{
    Serve {
        listener,
        make_service,
        _marker: PhantomData,
    }
}
```

**왜 이렇게 만들었나**
- accept 루프, 연결별 task, HTTP 처리를 함수 하나 뒤에 둡니다.
- 종료 처리는 `with_graceful_shutdown`으로 필요한 사람만 더합니다.
- 더 세밀한 제어가 필요하면 hyper를 직접 씁니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/order_checkout.rs`](examples/order_checkout.rs)

```sh
cargo run -p facade --example facade-example
```

| 볼 것 | 던질 질문 |
|---|---|
| 4개 주문 뒤의 재고 | 보상 코드를 지우면 숫자는? |
| `OrderError` | 재고 부족과 결제 거절의 대응은? |
| `release`가 실패할 수 있다면 | 무엇이 더 필요한가? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p facade`로 라이브러리 계약을 확인합니다.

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
**여러 부품을 올바른 순서로 부르는 일을 한 메서드로 감춘다.**

### 코넬 노트
#### Q. 호출자가 직접 하면?
- 수량 검사 → 재고 → 결제 순서를 모든 호출자가 알아야 합니다.

#### Q. 구조는?
- `OrderFacade<I: Inventory, P: Payment>::place_order(request)`
- 단계: `quantity == 0` 검사 → `reserve` → `charge` → `OrderReceipt`

#### Q. 오류는 어떻게 합치는가?
```rust
.map_err(OrderError::Inventory)?;
self.payment.charge(total).map_err(OrderError::Payment)?;
```
- 하위 오류를 감싸 **어느 단계에서 실패했는지** 남깁니다.

#### Q. 이 코드에 빠진 것은?
- `charge`가 실패해도 예약을 취소하지 않습니다. 이 예제의 `reserve`는 상태를 바꾸지 않아 문제없지만, 실제 재고라면 보상(취소)이 필요합니다.

### 요약
Facade는 단순한 입구를 제공합니다. 순서와 실패 처리 책임이 한곳에 모이는 것이 이점입니다. 비대해지면 "만능 객체"가 됩니다.

### 파인만식 설명
호텔 프런트에 말하면 청소·조식·택시를 알아서 처리합니다.

### 암기 카드
<details><summary>Q. 수량 0일 때 재고를 조회하는가?</summary>아니요</details>
<details><summary>Q. 금액 곱셈 overflow 처리?</summary><code>checked_mul</code> → <code>AmountOverflow</code></details>
