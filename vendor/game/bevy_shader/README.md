# RNKit의 셰이더 수명 수정

원본은 [bevy_shader 0.20.1](https://crates.io/crates/bevy_shader/0.20.1)이다. crates.io 아카이브의 SHA-256은 `c6666ae130a5d6c1be72e2669ee8ae8d1c7f641f3da37915f77cc1f85806a62b`이고 원본 커밋은 `a0577b5c6a7b208719dd761c5c6a7a539e472a97`이다. [MIT](LICENSE-MIT) 또는 [Apache-2.0](LICENSE-APACHE)으로 사용할 수 있다.

원본의 `load_shader_library!`는 셰이더 의존성을 유지하기 위해 강한 핸들에 `mem::forget`을 호출한다. 이 방식은 게임을 닫을 때 앱을 없애고 새로 만드는 RNKit의 사용 방식에서 게임마다 할당이 남는다. 핸들을 즉시 버리면 다른 셰이더가 가져다 쓰는 모듈이 너무 일찍 사라질 수 있다.

2026-12-30에 [src/lib.rs](src/lib.rs)에서 각 앱의 메인 월드에 비공개 리소스를 넣고 핸들을 보관하도록 변경했다. 월드를 해제하면 핸들도 해제된다. 다른 게임의 월드에는 접근하지 않는다. [Cargo.toml](Cargo.toml)에 기존 버전과 같은 `bevy_ecs` 의존성을 추가하고 배포를 껐다. 셰이더 소스 처리와 캐시 코드는 원본 그대로다.

상위 버전을 도입할 때는 [수명 검사](../../src/shader_lifetime.rs)를 먼저 확인한다. 원본 매크로가 앱 수명을 따르고 두 게임 중 하나만 닫는 검사와 전체 종료 반복 검사를 모두 통과하면 워크스페이스와 CLI 템플릿의 패치 항목을 함께 삭제하고 잠금 파일을 갱신한다.
