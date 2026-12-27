# 04. Interior Mutability

> `&self` 뒤에서 안전하게 바꿉니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
외부 계약은 읽기인데 내부에 캐시·통계 갱신이 필요한 경우를 처리합니다.

## 문제
`get(&self)`는 읽기 연산이지만 캐시에 저장해야 합니다. `&mut self`로 바꾸면 호출자 전체가 영향을 받습니다.

## 해결책
`RefCell`, `Cell`, `Mutex`로 가변 접근을 런타임 규칙 아래 둡니다.

## 구조

```mermaid
flowchart LR
    get_self["get(&self)"] --> 캐시[RefCell 캐시]
    캐시 -->|없음| 원본
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 공유 참조(`&self`)만 주어지는데 수정이 필요함(trait 서명, 콜백, 캐시)

**권장** (리뷰에서 판단)
- 논리적으로는 불변인 조회에 캐시·통계를 남김

**쓰지 않음**
- `&mut self`로 바꿀 수 있음: 그렇게 함

**코드로 강제하기**
- 스레드 간이면 `Mutex`/atomic(`Sync` 검사가 강제)
- `borrow` 범위를 함수 안에 가둠

## 구현 방법
1. 정말 `&self`가 필요한지 확인한다
2. 단일 스레드면 `Cell`/`RefCell`
3. 여러 스레드면 `Mutex`/`RwLock`/atomic
4. 빌림과 잠금 범위를 짧게 한다

## 장단점

**장점**
- 계약 단순
- 공유 상태 구현

**단점**
- `RefCell`은 위반 시 panic
- 잠금은 교착 가능

## 다른 패턴과의 관계
- Proxy 캐시의 구현 수단
- Actor는 공유 대신 메시지를 쓴다

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tokio watch의 공유 상태
`tokio-1.54.1/src/sync/watch.rs:296`

```rust
struct Shared<T> {
    value: RwLock<T>,
    state: AtomicState,
    ref_count_rx: AtomicUsize,
    ref_count_tx: AtomicUsize,
    notify_rx: big_notify::BigNotify,
    notify_tx: Notify,
}
```

**왜 이렇게 만들었나**
- 송신자와 수신자가 `Arc<Shared>`를 함께 가지므로 값은 `RwLock` 뒤에서 바뀝니다.
- 버전 같은 작은 상태는 atomic으로 따로 두어 값을 잠그지 않고 확인합니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/cached_repository.rs`](examples/cached_repository.rs)

```sh
cargo run -p interior-mutability --example interior-mutability-example
```

| 볼 것 | 던질 질문 |
|---|---|
| 원본 조회 횟수 | 캐시가 동작하는가? |
| `borrow` 중 `borrow_mut` | 언제 panic인가? |
| 스레드 공유 | `RefCell`이면 왜 컴파일이 안 되나? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p interior-mutability`로 라이브러리 계약을 확인합니다.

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
**겉은 `&self`, 안에서는 수정. 빌림 검사를 실행 중으로 옮긴다.**

### 코넬 노트
#### Q. 언제 필요한가?
- 여러 곳이 `&AuditLog`를 가진 채 기록해야 할 때.

#### Q. 구조는?
- `entries: RefCell<Vec<String>>`, `record(&self, ..)`는 `borrow_mut`, `entries()`는 **복사본** 반환

#### Q. 왜 복사본을 돌려주는가?
- 빌림(`Ref`)을 밖으로 내보내면 그동안 `record`가 panic할 수 있습니다.

#### Q. 도구 선택표는?
| 상황 | 도구 |
|---|---|
| 단일 스레드, `Copy` 값 | `Cell` |
| 단일 스레드, 그 외 | `RefCell` |
| 다중 스레드 | `Mutex`, `RwLock`, atomic |

### 요약
내부 가변성은 필요할 때만 씁니다. 컴파일 오류가 실행 중 panic으로 바뀌는 것이 대가입니다.

### 파인만식 설명
잠긴 유리 진열장이지만 투입구로 쪽지는 넣을 수 있습니다.

### 암기 카드
<details><summary>Q. <code>RefCell</code> 이중 <code>borrow_mut</code>?</summary>panic</details>
<details><summary>Q. <code>RefCell</code>은 <code>Sync</code>인가?</summary>아니요</details>
