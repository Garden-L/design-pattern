# 03 — Plugin system

Register different concrete implementations under names and execute them
through one object-safe interface. Adapt existing stores and a legacy reader,
cache successful store reads, and preserve typed errors and their sources.
Prerequisites: [chapter 02](../../chapters/02-structural/README.md) and
[chapter 04](../../chapters/04-rust-native/README.md).

From the workspace root:

```sh
cargo +stable run --quiet -p plugin-system
cargo +stable test -p plugin-system
```

The demo prints:

```text
Rust guide
Rust guide
loads=1
```

| Requirement | Pattern / original chapter | Project boundary |
| --- | --- | --- |
| Translate an existing API | [Adapter, chapter 02](../../chapters/02-structural/01-adapter/src/lib.rs) | DocumentPlugin adapts DocumentStore; LegacyAdapter adapts LegacyReader |
| Skip repeated successful reads | [Proxy, chapter 02](../../chapters/02-structural/07-proxy/src/lib.rs) | DocumentPlugin owns the actual CachedProxy from that chapter |
| Store heterogeneous implementations | [Boxed products, chapter 01](../../chapters/01-creational/01-factory-method/src/lib.rs), [heterogeneous nodes, chapter 02](../../chapters/02-structural/03-composite/src/lib.rs) | PluginRegistry stores Box<dyn Plugin>, making type erasure explicit |
| Preserve causes | [Error design, chapter 04](../../chapters/04-rust-native/05-error-design/src/lib.rs) | PluginError::App → AppError::Io → io::Error via source() |

[src/lib.rs](src/lib.rs) contains the object-safe `Plugin::execute(&self, key)`
interface, adapters, registry, and errors. Registering a blank name or duplicate
fails without replacing the original. Unknown names and blank document keys
return typed errors. Keys/names are otherwise exact, case-sensitive strings.
Store failures remain `PluginError::Store(StoreError)`; the upstream StoreError
does not implement Error, so it is retained as a variant rather than as a
`source()`. Legacy I/O failures preserve the complete error source chain.

[Tests](tests/plugins.rs) inject a fake Plugin through the public interface,
dispatch heterogeneous implementations, prove a cache hit skips the store,
prove failures are retried, downcast the I/O cause, and reject invalid inputs
before store access.

Plugins are compiled Rust implementations chosen at runtime. This is not a
dynamic-library loader or a stable binary ABI. The chapter proxy is
single-threaded with no expiry or invalidation; cache entries can grow and
become stale. LegacyAdapter does not add caching. For a closed implementation
set, prefer an enum; for one implementation, use the concrete type directly.
Exercise: add a third plugin and test its own success and error paths without
changing the registry. See the
[project lesson](../../docs/course/06-projects.md#plugin-system).

<!-- study-notes -->

---

## Study notes (Cornell)

### Q. 왜 `Box<dyn Plugin>`인가?
- 실행 중에 서로 다른 구현을 한 registry에 담아야 합니다.

### Q. 각 패턴의 역할은?
- Adapter: 기존 API를 `Plugin`으로 / Proxy: 성공 결과 캐시 / Error design: `source()` 사슬

### Q. 이것은 동적 로딩인가?
- 아니요. 컴파일된 구현을 실행 중에 고르는 것이며 안정 ABI가 없습니다.

## 요약
registry는 구현을 모른 채 이름으로 호출합니다. 캐시 무효화와 크기 제한은 남은 과제입니다.

## 발표·토론 (QEC)
| 질문 | 근거로 볼 곳 | 결론을 써 보기 |
|---|---|---|
| enum이 더 나은 조건은? | 위 README의 마지막 단락 | |
| 실패한 조회가 캐시되지 않는 이유는? | `chapters/02-structural/07-proxy` | |
