# mantyapi — Rust 비동기 + HTTP 학습 프로젝트

`mantyapi`는 외부 URL의 가용성을 주기적으로 체크하는 **Health Monitoring Service**를 만들면서
Rust의 비동기(async/await), HTTP 클라이언트(reqwest), HTTP 서버(axum), 백그라운드 워커, 에러 처리, 옵저버빌리티를 배우는 프로젝트입니다.

선행 학습: [`rust-study-mantylog`](https://github.com/zbum/rust-study-mantylog) (Rust 기초 8단계)

---

## 학습 워크플로우 (Claude와 협업)

- **사용자가 모든 학습 코드를 직접 타이핑**합니다. Claude는 `src/**`를 직접 편집하지 않습니다.
- Claude의 역할: 개념 설명, 실습 과제 제시, 작성된 코드 리뷰, 컴파일 에러 해석
- 사용자의 역할: 코드 작성, `cargo run` / `cargo check` 실행, 결과/에러 공유
- 스캐폴딩(`cargo new`, 의존성 추가, 샘플 데이터 파일 등)은 Claude가 도와줘도 OK

이어서 시작할 때 Claude에게 보낼 한 줄:
> "LEARNING.md 읽고 Step N부터 이어서 학습 진행하자."

---

## 만들 것 — `mantyhealth` 미니 서비스

외부 URL들을 등록받아 **백그라운드에서 주기적으로 fetch**하고, 그 결과(상태 코드/응답 시간/에러)를 **HTTP API로 조회** 가능하게 하는 서비스.

### API
```
POST   /targets                 등록    body: {"url":"...","interval_sec":30}
GET    /targets                 목록
GET    /targets/{id}            단건
DELETE /targets/{id}            삭제
GET    /targets/{id}/history    최근 체크 결과 목록
GET    /health                  서비스 자체 상태
```

### 데이터 모델
```
Target       { id, url, interval_sec }
CheckResult  { target_id, checked_at, status_code, duration_ms, error }
```

→ 인메모리 시작 (`Arc<RwLock<HashMap>>`). DB 추가는 옵션.

---

## 커리큘럼 (8단계)

| Step | 주제 | 핵심 개념 | 상태 |
|------|------|----------|------|
| 1 | tokio 기초 + 프로젝트 셋업 | `#[tokio::main]`, `async fn`/`.await`, `Future` trait, runtime | ✅ 완료 |
| 2 | HTTP 클라이언트 (reqwest) | 단일 GET, async 에러 처리, 응답 파싱 | 🟡 진행중 |
| 3 | 동시성 — join!/spawn/sequential | 세 패턴 비교, 시간 측정으로 차이 체감 | ⬜ 예정 |
| 4 | axum 서버 기초 | router, handler, extractor, JSON 요청/응답 | ⬜ 예정 |
| 5 | 공유 상태 | `Arc<RwLock<T>>`, axum `State` extractor, async ownership | ⬜ 예정 |
| 6 | 백그라운드 워커 | `tokio::spawn`, `tokio::time::interval`, channel | ⬜ 예정 |
| 7 | 에러 처리 + observability | `thiserror`, axum `IntoResponse`, `tracing` | ⬜ 예정 |
| 8 | graceful shutdown + 테스트 + 마무리 | `tokio::signal`, `#[tokio::test]`, README | ⬜ 예정 |

### 단계 간 흐름
```
1 → 2 → 3 ─┐
           ├→ 6 → 7 → 8
4 → 5 ─────┘
```
1~3은 클라이언트 쪽, 4~5는 서버 쪽, 6에서 둘이 합쳐짐.

---

## 디렉토리 구조 (예정)

```
mantyapi/
├── Cargo.toml
├── Cargo.lock
├── .gitignore
├── LEARNING.md          # 이 문서
├── README.md            # Step 8에서 작성
└── src/
    └── main.rs          # 시작은 단일 파일, 후반에 모듈로 분리
```

---

## 새 머신에서 시작하기

```bash
git clone https://github.com/zbum/rust-study-mantyapi.git
cd rust-study-mantyapi
cargo run                # 첫 빌드 시 의존성 다운로드 (시간 좀 걸림)
```

필요 환경: Rust 1.95+ (`rustup install stable`)
