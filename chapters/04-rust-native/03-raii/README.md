# 03. RAII

> 값이 사라질 때 자원도 정리합니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
자원의 수명을 값의 수명에 묶습니다.

## 문제
임시 디렉터리 삭제를 함수 끝에 쓰면 `?`로 일찍 반환할 때 남습니다.

## 해결책
`TempDir`의 `Drop`이 삭제합니다. 모든 반환 경로에서 실행됩니다.

## 구조

```mermaid
flowchart LR
    생성 --> 사용 --> 스코프_종료 --> Drop
    사용 -->|오류 반환| Drop
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 해제를 빠뜨리면 **누수·교착**이 나는 자원(lock, permit, 임시 파일)
- async에서 `.await`를 사이에 두고 자원을 잡음

**권장** (리뷰에서 판단)
- 진입/퇴장이 쌍을 이루는 작업

**쓰지 않음**
- 정리에 `await`나 실패 처리가 필요: 명시적 `close()`
- 정리할 것이 없음

**코드로 강제하기**
- 획득 함수가 guard만 반환
- 수동 `release`를 공개하지 않음
- `#[must_use]`

## 구현 방법
1. 자원을 소유하는 타입을 만든다
2. 생성자에서 획득한다
3. `Drop`에서 해제한다
4. 실패를 알려야 하면 명시적 `close`를 함께 둔다

## 장단점

**장점**
- 누수 방지
- 호출자 부담 없음

**단점**
- `Drop`은 오류를 돌려줄 수 없고 async가 아님
- `process::exit`나 abort에서는 실행되지 않음

## 다른 패턴과의 관계
- Object Pool의 Lease
- lock guard

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tokio의 MutexGuard
`tokio-1.54.1/src/sync/mutex.rs:964`

```rust
impl<T: ?Sized> Drop for MutexGuard<'_, T> {
    fn drop(&mut self) {
        self.lock.s.release(1);
        self.resource_span.in_scope(|| {
            tracing::trace!(
```

**왜 이렇게 만들었나**
- 잠금 해제를 잊을 수 없습니다. guard가 사라지면 permit이 반환됩니다.
- 조기 반환, `?`, future 취소에도 같은 방식으로 풀립니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/temp_workspace.rs`](examples/temp_workspace.rs)

```sh
cargo run -p raii --example raii-example
```

| 볼 것 | 던질 질문 |
|---|---|
| 오류 경로 | 디렉터리가 남는가? |
| 삭제 실패 | 누구에게 알리나? |
| `let _ = TempDir::new()` | 언제 삭제되나? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p raii`로 라이브러리 계약을 확인합니다.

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
**자원의 반납을 값의 수명에 묶는다.**

### 코넬 노트
#### Q. 구조는?
```rust
pub fn enter(&self) -> Guard<'_> { /* +1 */ Guard { tracker: self } }
impl Drop for Guard<'_> { fn drop(&mut self) { /* -1 */ } }
```

#### Q. 언제 `drop`되는가?
- 범위 끝, 조기 `return`, `?`, panic unwind, async future 취소

#### Q. `let _ = tracker.enter();`는?
- **즉시** drop됩니다. 유지하려면 `let _guard = ...`. 가장 흔한 실수입니다.

#### Q. 왜 `Cell`인가?
- guard 여러 개가 `&Tracker`를 공유하면서 값을 바꿉니다.

### 요약
RAII는 잊을 수 없는 정리입니다. `forget`, abort, 프로세스 종료에서는 실행되지 않으며 `Drop`은 async가 될 수 없습니다.

### 파인만식 설명
호텔 카드키를 빼면 불이 저절로 꺼집니다.

### 암기 카드
<details><summary>Q. guard 두 개가 살아 있으면 <code>active()</code>?</summary>2</details>
<details><summary>Q. <code>let _ =</code>와 <code>let _g =</code>의 차이?</summary>즉시 drop vs 범위 끝까지 유지</details>
