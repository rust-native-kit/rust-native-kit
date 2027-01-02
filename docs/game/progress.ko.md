# RNKit 게임 개발 진행 기록

[설계 기준과 9단계](design.ko.md)

## 지금 이어서 할 일

2027-01-01 20:58에 다시 정한 순서다. **혼자 하는 게임을 먼저 완성한다.** 서버는 마지막이다. 괄호는 9단계 번호다.

1. **휴대폰 마무리** (2·5). 앱 안 게임뷰를 아이폰에서 확인, 메모리 오래 재기, 소리와 전화·잠금 뒤 복귀.
2. **게임 화면 도구** (7). 끌어다 놓기, 진동, 화면 전환 효과, 글자 일부 색 바꾸기.
3. **이야기와 아이템** (5·6·7). 대화, 아이템과 가방, 퀘스트, 번역. Studio에서 편집하고 저장과 이어진다.
4. **맵과 시간** (7). 맵 자동 생성, 꺼 둔 동안의 시간 계산.
5. **카메라와 연출** (4·6). 1인칭 카메라, 컷신 편집기, 2D 뼈대 애니메이션.
6. **출시** (9). 결제 연결, 업적·순위표, 광고, 앱스토어용 빌드와 검사.
7. **Studio 마무리** (6). 실제 창에서 오래 작업하기, 모니터 여러 대.
8. **장르 확장** (4·7). 유닛 여러 개 선택과 서로 피하기, 자동차 물리, 음악 박자.
9. **서버** (8). 집 밖 접속, 부하, 보안 점검.

각 항목은 작은 예제로 확인하고 Mac, Windows와 아이폰에서 검사한다. 예제는 검증용이며 패키지에 게임 콘텐츠를 넣지 않는다.

### 이전에 적어 둔 것

8·9단계. 두 창 실행과 입력 되살리기를 Mac에서 완료했다. Windows 두 창도 확인했다. 이어서 [단계별 격차](implementation.ko.md#단계별-격차)를 순서대로 줄이고 있다. 2026-12-31 저녁까지 조명, 조인트, 복합 충돌체, 씬 전환, 트윈, 잔향, 스크롤, 거리별 표시를 더했다. [고급 렌더링](quality.ko.md#3d-화질-후속-작업)은 후속 작업으로 유지한다.

| 단계 | 확인한 코드 | 남은 일 |
|---|---|---|
| 1–3 | 루트 크레이트로 세션·입력·뷰포트·Apple·Android·Windows 표면과 2D/3D 렌더링을 이관했다. [Android 종료 수명](android.ko.md)과 [Mac·Windows의 합성 픽셀](windows.ko.md)을 검증했다. 농장 예제에서 양방향 상태 전달을 확인했다. | 로그인한 Windows에서 내장 뷰 조작, 모바일 재실행과 제품 단위 성능 확인 |
| 4 | `rnkit-physics2d` 구간 충돌·점프·발판, `rnkit-physics3d` 캡슐·경사면·계단·공간 검색, `rnkit-render`의 2D 추적과 3D 궤도 카메라 | 기기별 입력 지연, 실제 게임패드와 제어감 검토 |
| 5 | glTF 로더, `rnkit-game-assets`의 이미지 캐시, `rnkit-game-animation`의 상태 전환·신호·루트 이동·관절 보간, 패키지 컴파일러, 5개 버스의 믹서, 씬 음원과 청취자, 거리·장애물 감쇠와 저역 통과 필터, 2D·3D 템플릿의 원본·번들 로딩 | 모바일 장치 복구 검증과 대형 에셋 스트리밍 |
| 6 | `SceneDocument`와 `Prefab`, `SceneHistory`, `ComponentRegistry`, 버전 저장 및 체크포인트, macOS·WinUI Studio 호스트와 연결형 프리팹의 저장·동기화, Unity·Blender 키맵, 음원 등록·편집·미리 듣기와 2D·3D 거리 표시와 프로젝트 코드 실행, 로그인한 Windows에서 별도 창 조작 확인 | 속성 편집 확장과 반복 실행·복구 |
| 7 | 표면 길찾기와 행동 트리, 2D·3D 파티클, 화면 버튼과 HUD, Studio에서 생성·배치와 실행 | 씬 그래프에서 AI·경로 구성과 복합 화면 제작 |
| 8 | `rnkit-game-net`, `GameTick` 서버, 예측·보정, Lightyear 채널, 2인 UDP 루프백, 프로젝트 규칙과 서버 템플릿, Studio 실행 기록 저장·비교와 `rnkit-game-profiler` | 인증·영속화, 외부망·실기기, CPU·GPU 구간 추적 |
| 9 | Metal·DX12에서 3D 해상도 분리와 2D 합성 비교, 셰이더 도구, 4,096개 노드와 HUD 1,024개 CPU 비용 절감, 앱·프로젝트·플랫폼 진단 | 모바일 및 Windows에서 실제 표시 시각, 물리 장치·열·긴 프레임과 자원 측정 |

## 변경 기록

- 2026-12-29. 임시 게임 워크스페이스에서 시작한 호스트 검증이 SDK와 예제, CLI 경로까지 확대됐다. 그동안 루트 제품 통합을 미뤘다.
- 2026-12-30 15:52. 저장소 공통 `rust-toolchain.toml`, Cargo workspace와 Clippy 기준을 1.97.1로 맞췄다. 루트에서 `rustc -V`로 확인했다. 사용자 시스템 전역 Rust 설정은 유지했다.
- 15:54. 초기 기획과 후속 기술 선정 답변 전문을 대조했다. [설계 기준](design.ko.md)에 후속 설계의 크레이트 22개, 도구 5개, 9단계, 게임 3개를 복원했다.
- 16:00. 루트에 rnkit-game, core·input·host·scene, rnkit-gpu, rnkit-render2d·3d와 두 플랫폼 호스트, tools/rnkit-game-build를 이관했다. 예제는 examples/sunward에 두었다. Rust 1.97.1에서 `cargo check --offline -p rnkit-game --no-default-features` 통과(1분 45초). `cargo tree --manifest-path examples/sunward/Cargo.toml -p rnkit-gallery --depth 1`에 루트 크레이트가 보인다. Draw2D 도형 렌더러와 CLI 의존성 변경은 빌드 중이다.
- 16:09. `cargo check --locked --offline -p rnkit-game`와 `cargo build --locked --offline -p rnkit-farm` 통과. macOS [농장 앱](../../examples/farm/src/lib.rs)의 400포인트 Metal 게임뷰, RNKit 버튼 → 명령 → 다음 틱 → UI 콜백 → 44골드까지 AppKit 창에서 확인했다. 첫 개별 클릭은 재확인 중이다. CLI에서 2D·3D·Studio 독립 프로젝트를 생성했다. 이관한 모바일 진단용 임시 복사본 생성 6개 검증도 통과했다.
- 16:13. 독립 생성 프로젝트 3종 `rnkit game init` (2D / `--dimension 3d` / `--with-studio`)에서 엔진의 올바른 경로와 `cargo check --tests`를 확인했다. 기본 2D·3D 프로젝트는 게임 의존성 하나만 쓴다. 일반 앱에는 `cargo tree -p rust-native-kit -e normal` 기준 Bevy·wgpu·게임 크레이트가 없다. macOS 첫 클릭 수신을 수정한 후 [0](screenshots/farm.png) → [5](screenshots/farm-tap.png) → [44골드](screenshots/farm-button.png) 순으로 실제 창의 NSTextField 값을 읽었다. Apple·Android에 프레임 정책을 연결했다.
- 16:18. 4·5단계 작업 중. rnkit-game-assets에 PNG 크기 검증, 피벗과 제한 캐시를 만들고 rnkit-render2d의 Draw2D에 이미지와 텍스트를 연결했다. 이관 전 예제의 중복 컴파일 캐시만 정리해 작업 공간을 확보했다. 렌더 결과와 캐릭터 제어를 다음으로 확인한다.
- 16:23. 2D 에셋·카메라·물리 10개 검사 통과. `cargo test -p rnkit-physics2d -p rnkit-game-assets -p rnkit-render`. 이동 발판에서 마지막 높이를 다시 계산하고, 짧은 착지에도 이탈 직후 점프가 가능하게 고쳤다. rnkit-render의 시점·줌 변환, 시야 장애물 회피, 부하에 따른 품질 선택, LOD 이력 기능은 시뮬레이션 단계다. rnkit-physics3d에는 Rapier 기반 정적 공간과 캐릭터를 구현했고 경사·계단·카메라를 검증 중이다.
- 16:25. 3D 캐릭터와 카메라 검증 통과. `cargo test -p rnkit-physics3d --features rapier`. Rapier의 평면 접선 이동 신호가 경사면 미끄러짐으로 처리되던 문제를 바로잡았다. 18도/62도 경사, 0.22m/0.9m 턱, 벽 압박 180틱, 카메라 구체 투사, 착지를 검사했다. `SceneRunner`에서 키·패드 동작, 마우스, 손가락별 누름·이동·해제·취소를 지원한다.
- 16:30. 런타임, 콘텐츠·Studio, 품질 기준에 데이터 수명·실행 순서·편집 보존·판정 조건을 구체화했다. 규칙과 런타임 간 차이인 높은 주사율에서의 시각 보간, 명령 누적, 프레임 정지 직전 포인터와 모듈 의존성을 먼저 점검한다. 애니메이션, 단발 입력, 멀티터치 검사도 통과했다.
- 16:32. 화면·게임 큐에 기본 한도 1,024개와 `try_send`, `try_emit`, `queue_stats` 도입. `FrameTime` 표시 보간, 수동 한 틱 처리와 버린 시간 기록을 추가했다. 2D·네이티브 관련 자동 검사 24개 통과, GPU 전용 1개는 별도 실행 대상. `cargo test -p rnkit-game --no-default-features --test dependencies` 3개로 일반 앱·서버·차원별 물리·제작 도구 분리를 확인했다.
- 16:40. `cargo run --profile play -p bloomfall -- --replay`를 M1 Pro의 Metal에서 실행했다. 공개 API만 사용하는 [Bloomfall](../../examples/bloomfall)에서 [첫 장면](screenshots/bloomfall.webp), [공중 공격](screenshots/bloomfall-strike.webp), [보스전](screenshots/bloomfall-warden.webp)과 최종 클리어를 실제 창으로 확인했다. 헤드리스로 체크포인트 2곳, 보스 처치와 재시작도 통과했다. 이 캡처는 하단 시야 조정 전이다. Windows 등록 호스트는 SSH 접속 시간 초과.
- 16:46. Bloomfall Metal A/B 6회 완료. 기본 병렬과 메인 순차 설정을 번갈아 실행했다. 각 2,520프레임 중 120프레임 제외, [실측 요약](results/bloomfall-m1.json). 기본 병렬은 게임 루프 119.21–119.61Hz, p99 중앙값 11.681ms. 메인 순차는 p99 중앙값 13.275ms. Apple에서 렌더 스레드가 NSView를 잘못 접근하는 순차 설정을 수정했다. GPU 타임스탬프 미수집. rnkit-game-navigation의 A*와 역방향 흐름장 일치 검증도 통과했다.
- 16:54. Skyreach 3D 액션 기본 규칙, 22관절 캐릭터와 4종 캐릭터·보스 배치, 골격과 가중치 검증을 구현했다. `cargo test --profile play -p rnkit-render3d -p skyreach --lib` 7개 통과. 경사·계단 → 봉인 3개 → 레벨 2 → 보스 처치 → 게이트, 기둥이 공격을 막는지, 회피 무적을 검사했다. 화면은 환경 구성 뒤 검증한다.
- 17:04. Skyreach의 [Metal 초기 화면](screenshots/skyreach.webp)과 보스전을 확인했다. M1 Pro 2560×1440, High, 효과 추가 전 준비 120프레임 제외 1,180프레임의 게임 루프 평균 114.66Hz, p99 17.222ms. 새 HUD에서 HDR 3D와 SDR 2D를 섞을 때 이전 프레임의 체력·방향 표시가 누적되는 결함을 발견해 공용 overlay_camera를 수정 중이다. rnkit-render의 Lens3d 투영·역투영, 짧은 피격 정지 중 입력 보존을 추가했다.
- 17:12. 3D/2D 합성 정상화. HDR + 터치 버튼, Economy에서 클리어까지 확인하고 [검격](screenshots/skyreach-strike.webp)과 [공격 예고](screenshots/skyreach-warden.webp)를 기록했다. rnkit-render3d의 InstancePool로 꽃잎·파편을 재사용한다. 슬롯 인덱스 수와 활성 물체 수를 구분해 해제 검증. WaterPlugin으로 물결과 거품을 그린다. 첫 렌더 스케줄 끝과 파이프라인 준비 시간을 분리했다. 1회 CPU 시점 425 / 718ms. rnkit-game, host, Skyreach의 13개 검사 통과. RenderScale은 3D 이미지만 줄이고 입력과 HUD는 창 크기를 쓴다.
- 17:18. rnkit-game-save의 파일 크기 제한, 버전 이전, 세대 충돌 방지, 이전 정상본과 원자적 교체, 작업 스레드와 체크포인트를 구현했다. Skyreach의 각 봉인 직후부터 클리어를 확인했다. [3D 해상도 실측 12회](results/skyreach-m1.json) 중 High 100%→80% 비교에서 느린 프레임(16.67ms 초과) 중앙값 67→16회 / 1,812프레임. 창 해상도는 동일하다. 이 실험 이후 저장 연동이 추가됐다.
- 17:23. rnkit-game-scene에 SceneDocument, LocalTransform, Prefab, SceneHistory를 구현했다. 유효한 ID와 참조·계층 검사, 부모 변경의 월드 변환 유지와 기울어짐 거부, 선택과 함께 실행 취소, 분기 후 번호 재사용 방지, 독립 플레이를 확인했다. `cargo test -p rnkit-game --lib --no-default-features`에서 같은 SceneRecipe로 만든 두 ECS 트리의 참조가 섞이지 않고 한쪽부터 철거되는 것까지 통과. 두 게임에서 체크포인트별 클리어도 확인했다.
- 17:28. 실제 macOS 앱을 플레이 도중 종료하고 자체 저장본으로 새 프로세스를 실행해 두 게임을 각각 클리어했다. Bloomfall은 첫 사당 수집 7개 → 두 번째 사당 13개, Skyreach는 봉인 3개 → 수호자 4명 처치와 게이트 도착. target/resume-v1. `rnkit-shader-compiler`가 검증한 WGSL에서 리소스·엔트리, MSL, HLSL, SPIR-V를 출력했다. 추가 Metal Toolchain은 설치되지 않았지만 tests/restore.m에서 M1 Pro 런타임이 MSL을 컴파일해 두 단계를 파이프라인으로 연결했다. Windows SSH 재시도는 시간 초과.
- 17:35. `rnkit-game-assets`가 ID, 패키지 버전과 길이·의존성·체크섬 검증, 중복 요청 통합, 취소와 메모리 상한이 있는 로딩 스레드를 제공한다. `rnkit-asset-compiler`를 play로 빌드했다. 첫 두 게임의 변환 목록을 추가했다.
- 17:42. 에셋 변환 테스트 5개와 스트림·기존 이미지 보존 검사 통과. [2D 모바일용](screenshots/bloomfall-packed.webp), [3D 데스크톱용](screenshots/skyreach-packed.webp)을 Mac Metal 창에서 확인했다. `--features packaged`로 iOS용 패키지를 내장한 Mac Skyreach의 터치 UI와 자동 플레이 클리어도 확인. 2D 50,319,313→22,369,293B, 3D 25,153,536→13,045,316B는 전체 압축 해제 후 에셋 크기다. 기기 메모리 사용량이 아니다.
- 17:56. `rnkit-game-audio`와 Seedling·Firewheel 소스 노드를 두 게임에 연결했다. 게임별 오리지널 48초 Ogg, 공용 효과음 6개를 사용한다. 우선순위·정지·재시작·스트리밍 검사 5개와 실제 무음 장치 48kHz 월드 해제 3회 통과. `--replay --audio-report --mute`로 자동 전투 시 3D 누적 시작 44·최대 9개, 2D 55·8개. 믹서 누락 0회. iOS 컴파일과 겹친 Skyreach 시작 시 장치 Xrun 1회가 있어 부하 없는 상태에서 재확인한다. Windows 등록 주소의 SSH는 TCP 시간 초과.
- 18:04. iPhone 17 Pro 시뮬레이터에서 iOS QA 앱을 설치해 Bloomfall 보스전과 Skyreach 완주를 확인했다. 초기에 약 4.4초와 6초 회색 화면이 있어 첫 실행과 인게임 통계를 분리한다. Mac 무음 1,024프레임 버퍼 재측정은 두 게임 모두 장치 Xrun 0회, 출력 장치 재연결 후 해제 검사 3회 통과.
- 18:09. 사용자가 패키지 우선을 재확인했다. SDK에 viewport_changed, GameContext와 FrameTime의 안전 영역, 로딩 중 포인터 폐기, 초기화와 게임 구간 분리, 선택형 GPU 로딩 화면을 추가했다. 사용자 지시에 따라 개별 게임 콘텐츠 추가를 중단한다.
- 18:16. 공용 양방향 통신을 bridge.rs로 분리했다. 비동기 답장용 GameHandle::pinned, 세대별 명령·이벤트 폐기, UI에서 먼저 종료 처리, GameView::configure 추가. 렌더러 없는 테스트 9개 통과. 1,000회 테스트는 명령과 이벤트 객체 수명만 검사한다. iPhone 17 Pro 시뮬레이터에서 좌·우 62pt, 하단 20pt 규칙과 대기 제외 1,010프레임 기록. Android ARM64 패키징에서 rnkit-gpu 기본값 오류를 수정했다.
- 18:24. `rnkit game add`에 기존 앱·Cargo 멤버 자동 감지, 렌더러 선택, 충돌 보호, --dry-run과 단계별 교체를 구현했다. CLI 검사 15개 통과. Mac 화면에서 게임뷰 입력·네이티브 명령으로 0→5→44를 확인했다. `Simulation`, `GameTick`과 `TickStage`로 물리를 공용 틱에 연결했다. 2D·3D Rapier 강체 60틱 기록과 일시정지·지연 검사 통과. 2D 네이티브 일반 의존성 394→380개. Android 에뮬레이터의 빌드 동시 실행 결과는 22.98Hz로 목표 미달.
- 18:36. 독립 Cargo 프로젝트에서 `rnkit game add`를 두 번 실행하고 README의 게임뷰를 play로 빌드했다. `TickRate`로 게임·물리 60/120틱을 선택하고 `FrameStats`로 폴링·갱신을 분리한다. 합성 화면 간격 및 2D·3D Rapier, GPU·Apple·패키징 테스트 통과. [주기 설정](timing.ko.md)에 플랫폼별 요청 경로와 제한을 기록했다.
- 18:41. RNKit 실제 Mac 디버그 창에서 표시 정책을 실행했다. 120 요청 약 74회/초, 60·30 요청 약 60·30회/초, 물리 120틱, OnDemand 명령 1회/갱신 1회, Paused 갱신 0회. 최적화판은 별도 측정한다. `rnkit-game-input`에 기본 256개로 제한한 순서 큐, 일시정지 전 입력 폐기, 과부하 시 조작 취소 및 계수 추가. 입력 5개·SDK 10개·GPU 10개 테스트 통과. Android 터치마다 작업 스레드에 메시지를 전송하던 경로를 표면별 버퍼 교체로 변경했다. 등록된 Windows SSH 재시도는 TCP 응답이 없었다.
- 18:44. 최적화판 M1 Pro 내장 GameView 120 요청 120.00회/초, 60 요청 59.91회/초에 시뮬레이션 119.82틱/초. UI 디스패처로 표시 링크 재개를 연결해 2.5초간 OnDemand/Paused 폴링 300/300→1/0회, 복귀 120.00회/초를 확인했다. [실행 조건과 관측값](results/native-cadence-m1.json). 기본 기능 격리 테스트 3개와 GPU 테스트 11개 통과.
- 18:54. Android API 26 ARM64 SDK 최적화 빌드 통과. 설계상 22번째 공용 크레이트 `rnkit-game-net`을 추가했다. `net`과 `net-lightyear`를 선택할 수 있다. 입력·보정 4개, 패킷·채널 4개, 로컬 UDP 2인 240틱 1개, 의존성 검사 4개와 CLI 16개 통과. 조건과 결과. 64명에 메시지 포장까지 p99 10.625µs는 게임 부하와 망 전송을 제외한 수치다.
- 19:04. Android 같은 빌드 2,424×1,080, 이외 Cargo 빌드 제외 1,010프레임 33.96Hz, p99 68.483ms로 목표 미달. iOS 시뮬레이터용 이전 구성 빌드 통과. 공용 `CanvasSamples`와 실측 샘플 기록, `TickWorld`와 `ScenePlayer`, 2D·3D `SceneLens`, `SceneSource`를 구현했다. 앱과 별도 월드 틱 정합성 및 플레이백 검사 각 5개, 씬 14개·저장 7개 통과. `SceneHistory::save`는 원본 변경을 확인하고, `restore`는 이력에서 복구를 되돌릴 수 있다. `tools/rnkit-studio`로 독립 에디터를 구성 중.
- 19:06. Android ARM64 QA 모듈의 최신 빌드와 APK 생성을 확인했다. `CanvasSamples` 변경만으로 동일 바이너리에서 샘플 1개와 4개를 비교한다. Studio 빌드가 끝난 뒤 에뮬레이터에서 측정한다.
- 19:11. 독립 Studio 편집 모델 테스트 6개 통과. 드래그 이동 150회가 이력 하나로 기록된다. 취소와 중복 편집자, 변경된 원본 저장 충돌, 복구, 프리팹 재사용과 별도 월드 Play·Pause·Step·Stop 100회를 확인했다.
- 19:18. 동일한 최적화 Android APK를 4·1·1·4 샘플로 반복 측정했다. 주 루프 39.82~45.05Hz, 실제 틱 59.985~60.013Hz로 60Hz 화면 목표 미달. 기본 샘플 4를 유지한다. [원자료 요약](results/android-canvas-m1.json). `rnkit-game-profiler`가 시간당 틱·갱신 사이 시간·예산 초과 횟수를 계산한다. Studio 헤드리스 6개와 프로파일러 테스트 통과. 19:11 등록된 Windows 호스트 SSH가 TCP 연결 시한을 넘겼다.
- 19:30. Android 2D·3D 통합 SDK와 CPU 렌더 타이밍 선택 기능을 넣은 ARM64 검증 APK 빌드 통과. 에뮬레이터 60Hz 단일 모드, M1 Pro, MoltenVK. [같은 코드에서 전체·단색·단색·전체 순서 비교](results/android-render-m1.json). 모바일 실기기 없음. Studio macOS RNKit 실제 창에서 씬과 격자 렌더링, 입력 필드 레이아웃 확인. CLI 검사 16개 통과. `rnkit game init` 기본 템플릿 2종이 공개 `rnkit-game` 하나로 씬을 공유한다. 실제 별도 Cargo 프로젝트 2개의 `studio --check --import-assets`에서 각 120틱 통과.
- 19:37. 별도 프로젝트 `authored-2d`에서 에셋 번들을 적용한 macOS .app을 패키징해 실행했다. 2,304×1,440 Metal, 4샘플, 가벼운 단일 도형, 준비 180회 제외 1,020회, 119.54Hz·120.00틱/초, p99 11.135ms. 컴파일과 병행한 통합 확인용. 첫 실행에서 파이프라인 준비 3.17초를 측정해 신규 템플릿에 로딩 중 시뮬레이션을 보류하는 장치를 추가했다. `DrawingLayer`는 기존 Mesh와 도형 버퍼를 교환한다. 배열 3종 교환·동일 도형 유지·숨김과 복귀·외부 제거 복구 포함 5개 통과.
- 19:41. 독립 Studio의 실제 AppKit 창에서 생성·복제·취소·재실행·저장·프리팹·2D/3D 전환과 재생·정지(62 → 63 → 0틱)를 확인했다. `cargo build --profile play -p rnkit-studio --example rnkit-studio-check` 후 `target/play/examples/rnkit-studio-check`. Windows 내장 뷰와 farm 라이브러리 `cargo check --target x86_64-pc-windows-gnullvm` 통과. 등록된 SSH 주소는 연결 시간 초과. iOS 시뮬레이터 ARM64 앱 2종 패키징·고주사율 옵션 검사 통과. 실기기는 없다.
- 19:50. 신규 `game.json` 프로파일링 경로를 `rnkit-game-build`와 연결했다. 실행별 ID와 임시 파일 교체, 시뮬레이터·USB·미분류 구분, 회차별 예산 검사 추가. 측정 도구 5개, 기록 4개, CLI 게임 테스트 18개 통과. 새 프로젝트 폴더 안에서 `rnkit game studio --project scenes/main.scene --check --import-assets`로 2D·3D 모두 120틱, 1개 캐시 재사용. 첫 3D 패키지 빌드 도중 SDK 의존성 수정으로 초기 의존성 목록과 달라져 잠금 파일 갱신 후 재시도 중.
- 19:58. 독립 authored-3d를 Metal 2304×1440에서 실제 실행해 씬 도형 확인. 최초 실행에서 렌더 준비 7.49초, 재실행 308ms. 각 180회 제외 1,020회, 119.43 및 118.97회/초, p99 12.26 및 12.62ms, 단일 도형과 다른 컴파일 병행. `rnkit game profile --project … --rounds 2 --frames 420 --target-hz 120 --render-stats`의 별도 QA 앱에서 두 실행 ID와 330개씩 유효한 간격 수집. 이후 렌더 계측의 시작점을 로딩 완료 뒤로 조정했다. `rnkit-game-scene` 17개, Studio 8개 통과. 변경 충돌·삭제·보존·복제·재개와 손상 파일 대응 확인.
- 20:09. `rnkit game test`에서 기본 엔진과 도구 24개 패키지·기존 별도 규칙을 합해 147개 통과. CLI 게임 검사 20개 통과. 로컬 UDP 검증은 샌드박스의 바인드 제한을 해제하고 수행했다. 예산 측정과 일반 패키징 간 잠금 대기를 분리하고 OnDemand 비동기 파이프라인 대기를 추가했다. Windows QA 두 앱 PE32+ x86-64와 DLL 목록을 확인했다. Windows PC 실제 실행은 미확인. macOS 강제 6초 로딩 시험에서 숨긴 창의 커버 제출이 없고 보이는 창은 1.82초 제출, 6.32초 시뮬레이션 시작.
- 20:19. 숨긴 macOS 창에서 Metal 표면을 가져오지 못할 때 첫 렌더 시도 뒤에만 창을 드러내고 로딩 화면은 제출을 확인한 뒤 준비 상태로 넘어간다. 강제 6초 부하, 커버 제출 1.43초, 4초의 창 캡처와 6.40초 게임 시작 확인. `vendor/game/wgpu-hal`에 Metal 표시 측정 경로를 추가했다. `rnkit-game-apple`에서 view와 present를 분리해 독립 게임의 네이티브 UI 의존성을 피한다. `--min-present-fps`와 `--max-present-p95-ms` 검사, 기기 수집 6개·기록 6개·게임 CLI 21개 통과. Metal 콜백은 실행 검증 전. ARM64 기기 빌드 1차는 디스크 부족으로 중단.
- 20:33. `rnkit-game` 통합 네이티브 SDK를 사용해 새 2D·3D 프로젝트의 독립 창에서 Metal 실제 표시 시각을 검증했다. [4,800장 결과](results/metal-display-m1.json). 2304×1440, 각 1,200장, 119.50~120.00fps, 한 3D 실행의 최대 간격 16.667ms. 폰 성능과 구별한다. Android에서 VK_GOOGLE_display_timing을 사용한 선택적 조회를 구현했다. 순서·지연·만료 테스트 2개, 별도 QA ID의 모의 ADB 경로 등 빌드 테스트 7개, 기록 테스트 6개 통과. Windows 등록 주소는 20:27에 연결 시간 초과.
- 20:36. 프로파일러가 최대 표시 간격의 업데이트 번호를 기록한다. CSV로 Metal 기록의 576 → 577번을 대조하고, 표시 기준 통과·누락·미달 판정 확인. iPhone 전용 ARM64 QA 2종은 Mach-O IOS, 최소 iOS 16, 고주사율 설정과 Metal 표시 콜백을 확인했다. 개발 서명·설치·폰 성능은 미확인.
- 20:47. macOS의 제어된 창에서 초기 12회 모두 표면을 받지 못하고 대기하는 조건을 재현했다. `rnkit-game-apple`에 창 가림 해제 시 갱신을 추가했다. 최소화 뒤 3장이 모두 표시 생략된 사례를 확인하고 다시 검사 중이다. 잠금 파일의 추가 Apple 의존성을 반영한 `rnkit game test` 152개, 네이티브 구성 라이브러리 41개 통과. 추가로 표시 지연 횟수, 시작·종료 시 OS 열 상태, 선택적 `--gpu-passes`를 연결하고 기록 8개, 빌드 도구 7개, CLI 게임 21개 통과.
- 20:53. 20:52 사용자 지시로 [Studio 편집 환경과 직접 조작의 설계](studio-workspace.ko.md)를 추가했다. macOS 창 복원에서 12 → 15회로 재개한 뒤 편집 1회, 큐브의 가로 위치 48.57% → 61.30%, 기본 17단계 버튼 경로 통과. 표시 콜백 0인 경우 창 캡처를 실제 표시 증거로 쓰지 않는다. Android QA 2종 ARM64, 16KiB 정렬·v2/v3 서명·표시 시각 및 열 상태 심벌, iOS ARM64 무서명 재빌드 확인.
- 21:04. `tools/rnkit-studio/src/ui/`에 네이티브 도구 모음, 벡터 아이콘과 단축키, 검색·접기·가시성 계층, 재질 견본·RGB·축 필드, 프로젝트·콘솔·5초 시점 이동을 구현 중이다. 1420×864 AppKit 실창으로 여백을 수정하고 `rnkit-studio-check --pixels` 기본 17개 조작과 축소·복원 후 픽셀 이동을 확인했다. 추가 직접 조작과 보조 패널은 검증 중. [Mac 게임 5회](results/metal-workloads-m1.json)는 2560×1440, 첫 두 실행 준비 시간 초과, 첫 3D의 표시 시각 하나 무효. 뒤의 1,800장씩은 3D 118.55, 2D 119.07, 3D 118.42fps. 최대 표시 간격은 29–33ms로 지속 120fps 통과 판정은 보류했다.
- 21:18. 21:04 사용자 요청 반영 중. `rnkit-macos::watch_window_events`는 현재 창만 수신하고 해제 시 모니터를 제거한다. `tools/rnkit-studio/src/{handles,transform}.rs`에 동일 투영 이동 평면·회전 고리·방향 축과 키보드 변환을 추가했다. `tests/workflow.rs` 10개 통과. `ui/{keymap,input,actions}.rs`로 프로필 선택과 입력 분리, 명령 검색을 구현 중이다. 임시 AppKit 번들 첫 검사에서 자동 검색 포커스 문제를 수정, 실제 키 입력 Q/W/E/R과 G X 2 확정·되돌리기, R Z 90 취소와 F2 문자 편집을 확인했다. Reset에서 상태를 읽은 채 쓰던 패닉을 수정하고 재검사 중이다.
- 21:30. `rnkit-studio-check --keys --compact`로 기본 조작과 단축키 68단계를 통과했다. 1120×732 창에서 패널을 열고 닫을 때 카메라 갱신이 누락되어 자홍색이 되던 문제를 `rnkit_gpu::resize_native_window`로 수정했다. 602×460 → 892×460 → 1120×589 → 602×460 확인. 별도 --pixels 창에서는 유휴·복원 15→18회 후 실제 편집 19회, 검출한 물체의 가로 중심 47.58→57.79% 확인. 317개 모델에서 목록이 27쪽으로 분할되는 사용성 문제를 확인했다.
- 21:35. `tools/rnkit-studio/src/ui/outliner.rs`를 RNKit `list` 기반으로 교체하고, 317개 3D 모형의 27쪽을 스크롤 목록으로 통합. ID·이름 검색, 방향키, 접기/펼치기, 선택한 자식으로 이동 지원. `WithChanges`로 Inspector 입력과 저장·대상 변경을 같은 큐 항목으로 처리한다. 실제 1420×864 창 85단계에서 빈 이름 저장 거부, F2→gx7→⌘S 파일 재열기, #1 검색과 방향키, 되돌리기·다시 실행, 활성 버튼 hitTest를 확인. 미적용 회전·각속도는 기존 값을 보존한다.
- 21:39. `rnkit-studio`의 `camera.rs`에 화면 네 면과 원근을 이용한 자동 맞춤, 그룹 선택 맞춤 구현. 317개 오브젝트 3D 화면 검수와 편집 워크플로 14개 통과. 21:37 사용자의 배포 방식 질문은 `studio-workspace.ko.md`에 권장안으로 기록. 21:38 최초 스펙 재확인 요청에 따라 `cargo tree -p rnkit-game --features audio`를 점검했다. Symphonia 0.6.1, Seedling 0.9, Firewheel 0.15, CPAL 0.18.2. 독립 앱은 GameAudioPlugin을 추가하나 내장 게임뷰는 자동 등록 누락을 확인했다.
- 21:50. `crates/rnkit-game/src/scene.rs`에 게임 개발자용 `prepare_audio` · `ctx.play` · `ctx.audio`를 추가하고 `game_view` 오디오를 실제 음원 등록 시 초기화한다. 제어 핸들이 음원 및 작업자를 붙잡지 않도록 약한 참조로 분리하고 파일 기반 `Track::looping_file`을 추가했다. 오프라인 8개, Cargo 의존성 분리 5개 통과. 2D·3D·native·audio·physics2d/3d·net-lightyear·shader 통합 `cargo check` iOS·Android ARM64 통과. 실기기 측정 아님. Windows 및 Mac 내장 오디오 장치 검사 대기 중.
- 21:58. `rnkit-game`의 렌더·오디오·물리·동기화 선택과 차이를 [9단계 비교표](implementation.ko.md)와 [오디오 사용법](audio.ko.md)에 정리했다. Windows x86_64 GNU LLVM 통합 컴파일 통과. Mac 출력 기능 10개와 실제 장치·부하 3개 통과. 실제 장치에서 무음 출력과 정책 재연결 각 3회. 첫 내장 창 검사는 화면 빌더가 없어 실패해 `#[screen]`으로 수정했다.
- 22:00. `rnkit-game-assets`의 선택 기능 `audio`로 `AssetData::into_clip`과 `into_looping_track`을 추가했다. 원본 샘플 공유와 재생 상태 분리, `Audio::spatial`의 움직이는 음원 방향 변경을 오프라인 10개로 확인했다. `rnkit-asset-compiler` 6개 중 패키지 → 믹서와 손상된 재빌드 보존 포함. 의존성 검사 5개로 도구·기본 에셋에서 출력 장치 의존성 분리를 확인했다.
- 22:12. Mac 내장 창을 무음 출력으로 500회 생성·종료했다. 씬 약한 참조, 출력과 오래된 제어기는 모두 해제 조건을 통과했지만 Rust 할당 계측에서 오디오 월드당 5,288B씩 5개 블록이 남았다. 렌더러와 장치가 없는 최소 재현도 동일했다. Seedling 0.9.0의 선택 로더 `SampleLoader::new`가 구성 객체를 `Box::leak`으로 영구 보존하는 것을 확인해 `cpal,rand,reflect`만 선택했다. 장치를 끈 10·50·100회 모두 665,027B/3,521개로 같았다. 오디오 의존성 5개와 새 설정의 iOS·Android·Windows 컴파일 확인. Studio의 두 키맵과 초기화·접힌 패널 포커스, 작은 실창 101단계와 창 없는 19개 확인. [Studio 사용법](studio.ko.md) 갱신.
- 22:22. 수정 뒤 Mac에서 물리 출력 단독 10→100회 할당은 동일했다. 내장 뷰 500회 모두 닫히고 100·250·500회 각각 848,480B, 4,761건이었다. PCM 최적화 뒤 첫 100회 재검사에서 포커스 없이 표시된 Mac 창이 숨김 상태로 남는 사례를 재현했다. Apple 호스트에서 첫 표시를 재확인하고 회귀를 시작했다. [측정 자료](audio.ko.md).
- 22:26. 5·6단계. Mac의 첫 표시 보완 뒤 내장 뷰 100회와 새 프로세스 3회에서 출력·복원·해제 확인. 기본 및 작은 Studio 창 각 101단계와 단위·워크플로 33개 확인. 독립 호스트도 은행 준비 전에는 장치를 열지 않게 변경했다. 출력 모듈 16개, 별도 무음 하드웨어 3개, SDK 2개 통과.
- 22:31. SDK에 `SoundSource`, `SoundListener`, `SceneSounds`를 구현했다. 믹서의 세대별 상태와 큐 포화 시 취소를 포함해 출력 모듈 19개 통과. SDK 라이브러리 22개 중 씬 음향 5개는 부모·청취자 이동, 프리팹과 참조, 잘못된 수치, 격리된 해제를 확인했다.
- 22:38. Studio에 선택한 노드의 소리·청취자 편집과 재생 시에만 동작하는 작업 스레드를 연결 중이다. 새 프로젝트에는 `scene-audio` 선택 기능을 선언했다. `rnkit-game-assets`의 공통 경로 검사와 `ClipBudget`으로 개발 빌드와 배포 패키지의 용량 제한을 맞췄다. 에셋 컴파일러 6·빌드 8·CLI 21개와 Windows 엔진 재검사 통과.
- 22:48. Studio에서 2D·3D 씬의 소리와 청취자를 직접 편집하고 Play에서 확인할 수 있다. 오디오 그래프가 뱅크를 늦게 반환해도 닫힌 핸들은 즉시 요청을 거부하도록 수정했다. 장치 연결 상태와 실제 뱅크 해제를 분리했다. Mac 내장 뷰에서 무음 재생과 중단·복귀·해제를 500회 다시 측정 중이다.
- 22:51. Rust 1.97.1, M1 Pro. 500회 모두 씬 폐기, 재생 거절과 마지막 음원 뱅크 참조 반환을 확인했다. 10·50·100·250·500회 대기 시 Rust 할당 860,769 B / 4,764개로 동일하다. 장치 연결·복구와 출력 검사 3건, Studio의 출력 생명주기 5회 통과. SDK 음향 24건, 믹서 단위 19건을 50회 병렬 실행, 네이티브 48건, Studio·GPU 36건, CLI 21건 통과. 생성한 2D·3D의 원본과 패키지는 각 2건 통과. Windows 전체 기능 교차 검사 통과.
- 22:55. 기본 회귀 184개와 별도 성능 검사 통과. 실제 Studio 표준·작은 창의 키맵과 오디오 검증, Windows·iOS·Android 엔진 교차 검사 통과. [500회 기록](results/scene-audio-m1.json)과 [PCM 블록 비교](results/audio-blocks-scene-m1.json) 고정. 이후 청취자가 두 반복 음원 사이를 이동할 때 재생 가능한 슬롯이 하나면 가까워진 소리로 바뀌지 않는 문제를 테스트에서 재현했다. 예상 좌·우 [0, 0.25], 관측 [0.18518516, 0].
- 23:01. 청취자 이동, 같은 음량에서 현재 소리 보존, 우선 대사 종료, 직접 중지, 큐 포화 후 최신 위치 갱신을 통과했다. 콜백 중간 취소 경쟁도 고쳤다. 소리 2,048개에서 32개 선택 시 이동하는 청취자의 동기화 p95 중앙값이 115.15→72.29µs다. [비교 데이터](results/scene-sources-m1.json).
- 23:17. Studio에서 WAV와 Ogg Vorbis를 파일로 등록하고 취소·실패·중복 시 초안과 기존 파일을 보존하는 경로를 검증했다. 청취자 이동 처리 수정 뒤 내장 뷰에서도 500회 모두 음원 뱅크와 씬을 해제했다. 할당 추적 수치는 직전 계측 빌드의 별도 기록이다. 씬의 짧은 음원 목록과 검사 예산을 Studio·패키저·런타임에서 공유하도록 변경했다.
- 23:22. 패키지에서 누락된 시작 씬이 정상으로 통과하고 잘못된 설정을 허용하는 경우를 재현·수정했다. 기본 컴포넌트의 버스·음량·거리·리스너 검사를 공유한다. 변환기 9개, 패키저 8개, 창 없는 Studio 작업 흐름 18개 통과. 실제 CLI에서 2D·3D 각각 2,048바이트를 보고하고 480,001프레임을 거부하며 정상 파일과 수정 시각을 유지했다. 22개 오디오 단위 검사를 8스레드로 50회 반복 통과. Mac 48kHz 장치 재시작 3회에서 xrun 0건.
- 23:24. 기본 회귀 191건과 Studio 창 없는 경로, macOS 표준·작은 창, 장치 수명, 네 가지 템플릿 로딩 조합을 확인했다. 실제 rnkit game build에서도 2D·3D 모두 클립 ID를 명시해 컴파일 전에 차단하고 이전 패키지를 보존했다. Android와 iOS 기능 통합 교차 검사 통과. 차폐 기능 추가 전의 로컬 부하 검사 바이너리를 보존했다.
- 23:32. 공개 출력 API에 Occlusion과 SceneSounds::sync_with_occlusion을 추가했다. 24/48/96kHz 임펄스의 주파수 응답, 좌우 분리, 문이 움직일 때 보이스 교체, 판정 순환·한도, 큐 포화 뒤 최신 재전송과 중단·복귀를 확인했다. 청취자가 음원과 겹친 뒤 영구 무음이 되는 경우와 -0.0을 큰 음량으로 비교하는 오류를 회귀 검사로 고쳤다. 처음에는 이동 중 순위 계산 시간이 늘어 키를 한 번만 만들도록 최적화했다. Windows SDK 교차 확인 완료.
- 23:42. Rapier 3D의 실제 선분 충돌로 벽을 앞뒤로 옮겨도 같은 재생 핸들이 유지됐다. 6쌍의 [CPU 비용](results/audio-occlusion-m1.json)에서 2,048개 이동 씬의 동기화 p95 중앙값은 68.54→63.31µs, 블록 합성은 37.04→38.48µs였다. 매 틱 2,048개 전체를 상자와 검사하면 동기화 91.94µs다. [2D](screenshots/studio-audio-2d.webp)·[3D](screenshots/studio-audio-3d.webp) 화면은 실제 rnkit game studio --project로 열고 포커스 전에 캡처했다. 임시 앱의 이른 빈 화면과 구분한다. 기본 회귀 196개, 선택한 Studio·GPU 43개, Rapier 3D와 음향을 포함한 SDK 34개, 27개 오디오 검사의 50회 반복 및 48kHz 장치 재개 3회 통과. iOS와 Windows SDK는 교차 검사. Windows SSH 23:35 시간 초과.
- 23:50. 5·6단계. [패키지별 소스와 기능 선택](implementation.ko.md#앱에서-쓰는-패키지와-소스-위치)을 Cargo 멤버와 대조했다. 라이브러리 22개, 도구 5개, 플랫폼 어댑터 3개. 독립 소비자에서 일반 앱 → 2D·음향 → 3D·Rapier 3D·Lightyear 기능 추가의 의존 경로와 중복 적용을 검사했다. [실측 기록](results/audio-runtime-m1.json)에서 최신 내장 뷰 500회 종료, Mac 48kHz 출력 재시작 3회, Studio 5회 반환 통과. 임시 Rust 계측기에서 1·32·128·256 보이스 각 2,048블록 동안 명령과 믹서를 호출한 스레드의 할당·해제 0회. 디코더와 운영체제, GPU는 계측 밖이다.
- 23:52. 5·6단계. Rust 1.97.1의 독립 Cargo 앱에서 CLI가 설정한 native·2d·audio만 켜고 RNKit의 #[screen]과 game_view, 오디오 문서 예제 4개를 함께 macOS용 cargo check로 확인했다. 기본 검사 196개 통과·계측 1개 제외. 별도 네이티브 SDK 59개, Studio 43개, 오디오 출력 모듈 27개, 공개 예제 2D·3D 각각 원본·번들 확인. 최종 audio·physics2d·physics3d·net-lightyear·shader 통합 cargo check는 Android ARM64·iOS ARM64·Windows x86_64 GNU LLVM 통과. 검사 세트는 서로 중복될 수 있다. 23:51 Windows 접속 요청에 따라 설정과 로컬 경로, 특정 저장 대상의 SSH를 재확인했다. 인증 전 시간 초과. 실제 PC 주소와 sshd 상태를 PowerShell로 대조 중이다.
- 23:54. Windows에서 사용자가 확인한 현재 IPv4가 Mac의 저장된 windows 별칭과 일치했다. Windows OpenSSH 서비스는 실행 중이고 IPv4·IPv6 모두 22번 수신 중이다. 양쪽 게이트웨이는 같다. Mac에서 동일 대상으로 직접 TCP를 시도했으나 5초 뒤 연결 전 시간 초과였다. 서비스 시작 방식과 인증 상태, 수신과 클라이언트 도달 여부를 [검사 절차](quality.ko.md#7-windows-실행-환경-확인)에 구별했다.
- 23:59. Windows의 활성 프로필에서 Mac 전용 규칙이 예전 주소만 허용했다. 사용자가 현재 Mac의 단일 주소로 갱신 후 저장된 호스트 키 확인과 원격 컴퓨터 이름 확인을 통과했다. SSH 접속 성공. Windows 11 Pro, GTX 1660 SUPER, 디스플레이 설정 165Hz, MSVC 2019와 Windows SDK 19041 확인. 새 RNKit 전용 폴더에서만 Rust 1.97.1 x86_64-pc-windows-msvc를 준비하고 SDK 소스 해시와 Cargo 메타데이터를 확인했다. 이전 SSH 시간 초과 기록은 해결 전 상태다.

### 2026-12-31 KST
- 00:14. 2·3·5단계. Windows의 격리된 Rust 1.97.1 MSVC에서 SDK·GPU·Windows 호스트 검사, 기본 오디오 출력 장치의 무음 재연결, GTX 1660 SUPER의 DirectX 12 오프스크린 합성과 렌더러 종료를 확인했다. 픽셀 크기가 같고 배율만 바뀌면 이미지 카메라가 이전 논리 크기를 유지하는 오류를 Mac에서 재현했다. `rnkit-gpu`의 `NativeImageTarget`으로 투영을 갱신한 뒤 Mac과 Windows에서 다섯 조건이 통과했다. `RenderScale`로 3D만 절반 크기로 바꾸고 원상복구하는 조건을 추가해 Mac에서 여덟 조건이 통과했다.
- 00:18. 2·3단계. Mac Metal과 Windows DX12의 [실제 합성 표본](results/panel-composition.json) 여덟 조건에서 3D 내부 해상도·회전·DPI 전환 후 두 번 연속 HUD와 배경 색을 확인했다. 선택한 픽셀의 채널별 최대 차이는 8비트 기준 1이었다. Windows의 [실행 기록](results/windows-runtime.json)은 SDK·GPU·Windows 호스트 68개 통과와 명시적으로 켠 GPU 두 검사, 기본 장치 48kHz 무음 재연결을 분리했다. iOS ARM64 SDK 검사 통과. 6단계에서는 같은 편집 문서와 키맵을 사용하는 WinUI 창을 연결한다. 시스템 환경과 분리된 경로에 공식 SHA-512와 대조한 .NET 8 SDK를 준비했다.
- 00:35. 6단계. [Windows 런처](../../tools/rnkit-studio/src/windows_launch.rs)와 [WinUI 호스트](../../tools/rnkit-studio/hosts/windows)를 같은 RNKit 앱 진입점에 연결했다. 로그인한 창에서 도는 [검사](../../tools/rnkit-studio/hosts/windows/WindowCheck.cs)는 분리했다. Windows Studio 검사 30개와 실제 기본 출력 미리보기 5회 통과. SSH 세션에서 .NET은 시작했으나 Interactive=False 상태에서 XAML 시작 도중 0xc000027b로 종료됐다. 앱 생성자와 RNKit 화면 로드 전이다. Mac은 터미널에서 키 창이 없는 경우를 발견했고 앱 번들로 열어 표준·최소 창의 단축키와 이전 편집 흐름을 확인했다. iOS와 Android ARM64는 이번 렌더링 변경을 포함해 두 차원의 물리, 오디오, 네트워크, 셰이더가 함께 켜진 SDK 검사를 통과했다.
- 00:42. 2·3·6단계. macOS의 서명한 [앱 실행 경로](../../tools/rnkit-studio/src/macos_launch.rs)로 편집기 포커스와 단축키를 확인했다. `rnkit game test`가 196개 통과, 1개 명시적 제외다. Mac Metal의 [합성 검사](../../crates/rnkit-game/tests/composite_gpu.rs)는 비정수 배율·홀수 크기 포함 14조건 통과, 동적 해상도 64회 변경 뒤 64개 이전 이미지의 앱·렌더 자산 해제를 확인했다. Windows에서도 새 조건과 최적화 빌드를 검사한다.
- 00:45. 2·3단계. Windows 11의 GTX 1660 SUPER에서 SDK 68개와 별도 DX12 검사 두 개를 통과했다. Metal과 DX12의 14조건, 각 5개 표본의 최대 색 차이는 채널당 1이다. 양쪽 모두 축소 텍스처 64개의 약한 참조와 두 자산 저장소를 확인했다. macOS 1120×732 편집 창의 키·재생·오디오·저장과 기존 파일 생성 거부도 재확인했다.
- 00:48. 6단계. 실제 [Studio 뷰포트 검사](../../tools/rnkit-studio/src/viewport/gpu_test.rs)가 Mac Metal과 Windows DX12에서 저장 전 속성 반영, 2D → 3D → 2D 픽셀 변화, 정지·한 틱 진행과 재연결, 이미 닫은 뷰의 저장 거절까지 통과했다. 로그인 창의 최종 합성 단계에 필요한 DXGI 역배율 적용을 추가한다.
- 00:53. 2단계. WinUI 배율 반영과 단위 행렬 복원 코드를 넣었다. 실제 PC에서 논리 좌표 회귀 검사는 통과했다. 세션 0은 DX12 장치와 큐를 만들고 CreateSwapChainForComposition에서 0x887A0022를 반환했다. DXGI 행렬 읽기와 WinUI 창 표시 검증은 로그인 세션에서 이어야 한다.
- 01:07. 3·6·9단계. [자세 갱신](../../crates/rnkit-game/src/playback.rs)과 [3D 표시기](../../crates/rnkit-game/src/scene_render.rs)에 변경 추적을 넣었다. [4회 교차 측정](results/scene-cpu-m1.json)에서 4,096개 도형의 정적 CPU 반영 p50이 268µs에서 56µs로 줄었다. 기존 SceneSource와 사용자 배열은 전체 대조 경로를 유지한다. 생성한 독립 3D 앱의 컴파일·120틱, macOS 1120×732의 실제 UI, CLI 21개와 기본 엔진 199개 통과. Windows SDK 74개와 최적화 DX12 14조건 통과. 최적화된 편집기에도 새 표시기를 반영하고 있다.
- 01:11. 2·6·9단계. [Android 종료 처리](../../platforms/android/rnkit-game-android/src/worker/close.rs)가 작업 스레드 종료 뒤 대기 중인 모든 요청에 한 번씩 알린다. 동시 요청 2,048개를 포함한 단위 검사 6개를 통과했다. Android 및 iOS ARM64 play 기능 조합 확인, Windows play 호스트 빌드·DX12 합성 및 Studio 뷰포트·재생 및 믹서 검사도 통과했다. Android 생명주기 실측과 로그인한 Windows 창은 별도 확인한다.
- 01:18. 1·2단계. 새 RNKit 앱에서 Android ARM64 디버그 APK 빌드와 설치가 성공했으나 첫 실행에서 동적 로더가 android_main을 찾지 못해 종료됐다. NDK llvm-nm으로 미해결 참조를 재확인했다. 기존 갤러리는 직접 이 함수를 정의하므로 검출하지 못했다. Mac 호스트를 사용하는 Android 36 가상 장치가 Apple M1 Pro를 Vulkan 장치로 선택했다.
- 01:26. 1·2·9단계. 내장 전용 앱을 위한 [Android 연결 코드](../../platforms/android/rnkit-game-android/src/activity.rs)로 초기 로딩 실패를 해결했다. Android 36 가상 장치에서 100회 진입, 장면·월드 해제 100회 및 콜백 300건을 확인했다. 작은 ARM64 연결 실험에서 통합 최적화(fat LTO) 시 강한 심볼과의 충돌을 발견해 NDK의 [별도 오브젝트](../../platforms/android/rnkit-game-android/src/activity.S)로 바꿨다. 재측정 시 LTO off·thin·fat의 내장 및 독립 6개 연결과 생성 프로젝트의 독립 진입점 선택을 확인했다. 최신 macOS 번들의 서명과 편집 창 검사도 통과했다.
- 01:33. 2·9단계. [표면 종료](../../platforms/android/rnkit-game-android/src/surface.rs) 메시지가 GPU 정리까지 화면을 소유하고 JNI 프록시는 약한 참조만 보유한다. 수정 전후 Android 36 ARM64 에뮬레이터의 각 500회에서 장면·월드 각 500개, 닫기 콜백 1,500건, Vulkan 장치·인스턴스 생성과 해제 각 10건이 맞았다. 200·300·400·500회에서 Java 회수 요청 전 Rust 할당량은 717,478 → 655,078바이트, 요청 후 모두 592,830바이트였다. 프로세스 전체 PSS 감소를 뜻하지 않는다. 기본 SDK 검사 207개, CLI와 빌드 도구 83개, 별도로 실제 APK 패키징 검사가 통과했다.
- 01:37. 2·8단계. Android 36에서 [공개 GameView](../../crates/rnkit-game/src/view.rs)를 이벤트 콜백 안에서 제거하는 100회 검사에서 늦은 명령 거부·이벤트 수신기 해제 각 100회와 표면 종료를 확인했다. 2D CLI 독립 프로젝트의 ARM64 NativeActivity를 실행해 전경 픽셀, 디버그 240프레임, 120.11틱/초 및 35.79회/초 메인 루프를 확인했다. Vulkan은 개별 표시 시각을 주지 않았다. 별도 Android 합성기 표본에서 같은 레이어의 연속 표시 127건을 읽었다.
- 01:44. 2·8·9단계. Android 36에서 [명시적 GC 요청 없이 500회 닫기](results/android-lifetime.json)를 완료했다. 장면과 월드 각 500개, 콜백 1,500건, Vulkan 장치 10개 해제 확인. [프로파일러](../../tools/rnkit-game-build/src/package/capture/surface.rs)에서 2회 디버그 캡처 뒤 별도 레이어 표본 37.42·38.56 frames/s를 기록했다. 시뮬레이션 119.87·120.10 ticks/s와 구분한다.
- 01:47. 8·9단계. [Android 실행과 종료 검증](android.ko.md)에 두 진입 경로, 반복 검사 재현법, GC 요청 전후 힙과 실제 레이어 표본의 판정 범위를 기록했다. 기본 `rnkit game test` 209개 통과, 별도 검사 3개. 기존 `game report`는 갤러리 형식만 읽는다.
- 01:54. 8·9단계. [리포트 작성기](../../tools/rnkit-game-build/src/package/capture/report.rs)와 [탐색 화면](../../tools/rnkit-game-build/src/package/capture/project.html)을 `rnkit game profile` 및 `rnkit game report`에 연결했다. 2D 최적화 앱의 60Hz 가상 화면에서 2회 메인 57.55·59.28회/초, 틱 119.90·120.03회/초, 별도 레이어 59.52·60.04장/초. 실제 리포트는 Chromium 320·390·768·1024·1440px에서 키보드, 선택, 확대, 회차 전환, 외부 요청 없음 확인. 패키저 Mac 16개, Windows 15개 통과.
- 02:02. 1·8·9단계. 실제 Windows에서 `rnkit --version`부터 0xC00000FD로 종료됨을 재현했다. MSVC 디버그 빌드의 clap 명령 생성 함수 세 개가 634,568 + 276,216 + 125,224바이트를 중첩 사용했다. [CLI의 큰 옵션 그룹](../../tools/rnkit/src/main.rs)을 분리하여 1MiB 기본 설정에서 새 [실행 파일 검사](../../tools/rnkit/tests/short_commands.rs), Windows `game init` 2D를 통과했다. 변경 전후 Mac 도움말 10개 동일. Android 3D 기본 2회 표시 표본 29.18·29.86장/초, 순차 시스템 실행 43.45·42.96장/초. 120틱 유지. 기본값 변경 전 교차 재측정한다.
- 02:09. 2·8·9단계. [2D·3D SDK 측정 기록](results/android-profiles.json)에 순차 실행을 독립 창에 통합한 결과와 폐기한 CPU 메시 실험을 구별했다. 3D CPU 메시 실험은 약 60회로 표시됐지만 실제 두 캡처에 도형이 사라지고 중앙 변화 픽셀 수 0이었다. 변경을 되돌렸다. 정상 3D는 같은 검사에서 31,283개, 2D는 9,420개 픽셀이 변했다. Windows 2D x64 산출물 51,978,752바이트 확인. 3D는 Cargo 의존성 캐시를 보충해 진행 중이다.
- 02:15. 8·9단계. 화면 변화 검사와 도구를 Rust 1.97.1로 빌드하고 [측정 절차](../../crates/rnkit-game/src/measure.rs)와 [기록 형식](../../crates/rnkit-game-inspect/src/motion.rs) 단위 검사를 통과했다. Android 전용 QA 패키지에서 실제 표시를 확인 중이다.
- 02:18. 8·9단계. Windows 11 MSVC에서 같은 `rnkit game init/build`로 만든 2D 51,978,752바이트·3D 67,858,432바이트 PE x64와 패키지 영수증을 검사했다. CLI 진입 함수의 스택 예약이 같은 조건에서 634,568→368,968바이트로 감소했다. Android 2D 2회, 3D 2회 화면 검사 통과 후 도형을 뺀 3D 두 회차는 약 60 updates/s여도 `Uniform`으로 비정상 종료하고 원본과 리포트를 보존했다. [구현](../../crates/rnkit-game/src/measure/motion.rs).
- 02:29. 2·3·8·9단계. [호스트](../../crates/rnkit-game-host/src/lib.rs)와 [씬 카메라](../../crates/rnkit-game/src/scene_render.rs)에 Ranchu 단독 창 최적화를 적용했다. SDK 기본 카메라를 만들 때만 직접 그리기를 선택한다. 257개 도형 정지 화면 6장의 2,424×1,080 전체 RGBA 일치, 256개 회전 시 22.15·22.40→57.85·56.21 updates/s. 프로파일러의 JSON 비교는 빈 화면, 정지 실패, 측정 조건 불일치를 거부한다. [Windows SDK](windows.ko.md) 76개, 별도 GPU 2개, CLI 47개 통과와 x64 2D·3D 재빌드를 확인했다.
- 02:38. 2·6단계. [SceneFrame](../../crates/rnkit-game/src/scene_frame.rs)과 [좌표 검사](../../crates/rnkit-game/tests/frame.rs)를 추가했다. 18가지 2D·3D 화면/기준 크기 조합에서 투영과 역투영을 확인했다. [Studio 화면 설정](../../tools/rnkit-studio/src/screen.rs)에 자유·휴대폰·태블릿·데스크톱·16:9·정사각형과 회전·가이드 기능을 연결 중이다. 기존 기본 회귀 최종 218개 통과 3개 기본 제외, 렌더링을 켠 별도 테스트 153개 통과 5개 제외. 수치는 중복되며 최신 Studio 반영 전 결과다.
- 02:41. 2·8·9단계. Mac Metal 독립 창에서 기본 2D, 3D 장면을 각각 준비 90장 뒤 720장씩 2회 재측정했다. 초당 표시 수는 2D 118.03·119.67, 3D 120.00·120.00이다. 표시 시각 누락이 없고 네 번 모두 화면의 움직임이 확인됐다. 검사 원본은 `target/game-metrics/mac-play-{2d,3d}-2`에 있다.
- 02:51. 2·6·9단계. [공통 화면](../../crates/rnkit-gpu/src/viewport.rs)의 소수점 경계 오차를 재현해 수정했다. 512가지 크기의 경계 각 6곳에서 SDK와 편집기 판정이 일치한다. [Metal 측정 8회](results/standalone-mac.json)와 비교 및 오프라인 리포트 확인을 마쳤다. Windows Studio의 일반 및 검사 WinUI 호스트가 빌드됐다. Mac AppKit에서 가려짐과 별도로 마지막 이미지의 표시 시각 0을 관찰해 [복구 계약](runtime.ko.md#요청식-뷰의-마지막-표시)을 기록했다.
- 03:01. 2·6·9단계. [표시 제어](../../crates/rnkit-gpu/src/frame.rs), [Apple 표시 콜백](../../platforms/apple/rnkit-game-apple/src/present.rs)과 [Studio 조작](studio.ko.md#휴대폰과-태블릿-화면-확인하기)을 갱신했다. [실측 기록](results/studio-screens.json)에서 Metal과 DX12의 9개 상태 33개 표본이 일치했다. 실제 Mac 창 2D 1,889노드, 3D 317노드와 1120×732 키·오디오 검사가 복원까지 통과했다. 기본 검사 227개 통과, 별도 실행 3개. Windows 검사 앱과 일반 호스트 재빌드, 로그인 데스크톱의 실제 동작은 미확인.
- 03:06. 5·6단계. [프로젝트 필드](../../crates/rnkit-game-scene/src/catalog.rs)와 [게임 등록기](../../crates/rnkit-game/src/instantiate.rs)에 컴포넌트 정의와 검증을 구현했다. 10종 속성, 범위·중복·잘못된 참조의 롤백, 복제와 Rust ECS 등록 검사를 통과했다.
- 03:15. 6·9단계. Studio의 공개 필드 편집 모델, 재생 중 보호, 되돌리기, 복구, 프리팹, 외부 정의 충돌 검사 5개를 통과했다. RNKit [입력란](../../tools/rnkit-studio/src/ui/components.rs)을 Mac에서 빌드했다. 사용자 PC는 SSH 세션 0, 같은 계정의 로그인 바탕화면은 세션 1이다. Windows Shell의 현재 콘솔에서 Desktop 열기를 통해 Studio 세션 1 실행까지 도달했지만 rnkit_host_windows.dll에서 0xc0000409로 종료됐다. 표시 성공으로 간주하지 않는다.
- 03:24. 6·9단계. 같은 계정의 Windows 기본 셸이 현재 바탕화면에 연 검사 창에서 시작 직후의 두 오류를 찾아 수정했다. RenderInstance는 [RenderApp](../../platforms/windows/rnkit-game-windows/src/surface.rs)에서 읽어야 하고 [SwapChainPanel](../../platforms/windows/rnkit-windows/src/pointer.rs)에는 Background를 쓰지 않는다. 세션 1에서 17개 조작과 저장 후 노드 2개 재검증을 통과했다. 실제 DXGI 배율 5조건도 확인했다. 03:22 KST에 studio-review-3d 317노드를 일반 Studio로 열었다. 사용 중이므로 닫거나 그 출력 폴더를 덮어쓰지 않는다. Mac은 같은 문서로 프로젝트 속성 편집·제거·복구를 통과했다.
- 03:31. 6·9단계. [Mac 편집 화면](screenshots/studio-components.webp)과 Windows 로그인 WinUI에서 컴포넌트·노드·에셋 편집, 삭제 확인, Undo, 저장, 비공개 필드 보존을 검증했다. WinUI 검사 창은 32개 동작을 통과했다. 사용자가 03:23경 디버그 편집 창에서 회전·확대가 느리고 2D를 누르면 종료된다고 보고했다. 해당 PID의 ucrtbase.dll 0xc0000409를 확인했다. 317노드 문서를 디버그와 play에서 각각 여섯 번 2D·3D로 왕복했을 때는 종료되지 않았다. 03:28부터 같은 파일의 사본 studio-review-play를 최적화된 일반 Studio로 열었다. 사용자 작업은 닫거나 수정하지 않는다.
- 03:36. 2·6·9단계. Windows WinUI 최적화 창 902×592에서 317노드, 720건의 회전·확대 후 2D·3D 전환을 재현했다. 카메라 반영 49.11회/초, 입력 3건 중앙 10µs, First→Last 1073µs, First→Render Cleanup 18771µs. 전환 12회와 문서 보존은 통과했다. 표시 주사율과 구별한다.
- 03:40. 2·6단계. [Windows Studio](../../tools/rnkit-studio/src/viewport.rs)에서만 초기 3D 카메라에 SDK의 DirectSceneDrawing을 적용해 검증한다. 317노드, 그림자·해상도 유지. 간접 그리기 2회가 51.58·49.57회/초, 직접 그리기 2회가 102.66·94.14회/초였다. 카메라 생성 뒤에는 전환하지 않는다. 나머지 플랫폼과 게임 SDK 기본값은 유지한다. 품질·대규모 씬·메모리·종료를 별도 검사한다.
- 03:41. 5·6단계. 편집기에서 정의한 게임 필드 제약을 씬과 프리팹을 빌드할 때도 검사하도록 [콘텐츠 계약](content.ko.md)에 추가했다. 캐시를 재사용하거나 에셋 목록이 하위 경로에 있는 경우와 변환 실패 시의 번들 보존을 확인한다. Mac Metal에서 Windows 후보 경로와 기존 경로의 317노드 400×300 출력 5장이 모든 픽셀에서 일치했다.
- 03:45. 2·6·9단계. Windows DX12에서 317·65노드 모두 400×300 출력 5장씩 전 픽셀이 일치했다. 직접 그리기와 SDK 순차 스케줄을 함께 쓰자 카메라 반영은 139.84~155.88회/초, 3회 720명령씩 누락 0. 직접 그리기 상태로 100회 전환하며 저장 파일 불변, 전용 메모리 12회 965677056B, 100회 965033984B. 사용자가 겪은 종료는 원인 미확정. [입력 재현](../../tools/rnkit-studio/src/ui/input/camera_check.rs)에 주 버튼 드래그 도중 전환 검사 추가. 원본 진단용 창과 사용 중인 프로젝트는 보존한다.
- 03:52. 6·9단계. 사용자 피드백. Windows 일반 창에서 클릭해도 동작하지 않는 버튼이 많음. 기존 버튼 자동화의 Invoke 경로는 포인터 적중과 실제 조작 가능 여부를 증명하지 않는다. 미구현·조건부·입력 오류를 대조하고 우선 수정한다. Windows 원본 창을 조작하거나 닫지 않는다. 최근 Mac 기본군 239 통과·3 제외, WinUI DXGI 행렬 및 77개 빌드·편집 검사 통과.
- 03:55. 6단계. 사용자가 재확인한 대상은 Windows Studio 왼쪽이다. 원본에서는 재생·일시정지 중 계층 선택과 편집이 모두 막히고 프리팹 없는 경우 하단 5개 컨트롤이 비활성이다. [WinUI 검사](../../tools/rnkit-studio/hosts/windows/WindowCheck.cs)에 앱 내부의 실제 좌표 적중 검사를 추가했다. 재생본 전용 선택과 원본 이력을 분리하고, 사용 가능한 조작을 중심으로 하단 안내를 바꾼다.
- 04:02. 6·9단계. Windows에서 폭을 바인딩한 when이 세로 StackPanel이라 317행이 모두 펼쳐지고 Child가 y=8420까지 밀렸다. [패널](../../tools/rnkit-studio/src/ui/layout.rs)에서 폭을 바깥 레이어로 옮기고 양축을 채웠다. WinUI 임시 317노드에서 8242 중 418, 스크롤 0→7824→0, #317·#1 선택, 눈·Undo·Box·Undo, 원본 불변. 미리보기 선택 분리 후 편집 테스트 27개 통과. 사용자가 일반 RNKit까지 같은 문제인지 확인·수정 요청.
- 04:07. 공통 UI, 6·9단계. [엔진 의존성 없는 테스트](../../crates/rust-native-kit/tests/regions.rs)에서 고정 폭 또는 동적 폭 + 남은 높이를 줘도 Stack(Vertical)이 되는 두 실패를 재현했다. [런타임](../../crates/rnkit-runtime/src/lib.rs)에서 고정·바인딩·채움·가중치 축을 구분하고 양축을 할당한 when/switch_view만 뷰포트로 사용한다. [WinUI](../../platforms/windows/rnkit-windows/src/views.rs)는 BoundSize를 기존 컨트롤에 반영하고 가중치 축의 ScrollViewer를 기본 길이에 고정하지 않는다. Studio 임시 래퍼를 제거했다. macOS·Windows regions/scroll/overlay 각 26개와 AppKit 실창 컴포넌트 저장 재검사 통과.
- 04:17. 6·9단계. MT·DX12 실측에서 317노드의 직접·간접 그리기 결과가 5개 시점에서 픽셀 단위로 일치했다. [WinUI 검사](../../tools/rnkit-studio/hosts/windows/WindowCheck.cs) 일반 창과 최대화 창에서 임시 래퍼 없이 목록 317개, 스크롤 7817·7672, 첫·끝 선택, 표시·Undo, 생성·복제·삭제·검색, Play 선택 격리·Stop 복원, 패널 축소와 복원 모두 통과. 실제 휠 검증은 남았다. 기본 SDK 검사 240개 통과, 3개 제외. Windows 사용자의 기존 창과 프로젝트 유지, 별도 일반 최적화 실행본과 격리 프로젝트 빌드·검증.
- 04:21. 6단계. [Windows 측정](windows.ko.md#계층-스크롤과-카메라)에서 합성 입력을 Stage::Input보다 앞에 넣자 27번째 입력에 2D 전환, 이후 12회 전환 통과. 사용자 종료는 스택이 없어 원인 미확정이다. 일반 실행본 Optics study - Updated와 기존 창이 로그인 세션에서 모두 유지됐다. 두 창과 두 사용자 프로젝트에 추가로 손대지 않는다. 고급 렌더링은 보류, 사용자 04:19에 9단계까지 진행 요청.
- 04:28. 6단계. [프로젝트 시뮬레이션](../../tools/rnkit-studio/src/linked.rs)에서 60Hz 편집 문서의 저장 전 항목으로 프로젝트 규칙을 세 번 실행해 각 120틱과 이벤트 10개를 확인했다. 임시 Cargo 런처와 SDK try_game_view의 실패 전달, 게임 전용 뷰 연결 작업을 진행 중이다.
- 04:36. 6단계. `rnkit game studio --with-game --check`의 2D 120틱·이벤트 10개와 3D 60틱·이벤트 5개를 각각 60·120Hz 미리보기와 대조했다. Windows 임시 창 31에서 저장 전 복제, 로드 실패 복귀, 재실행, 27→28 한 틱, 재시작과 중지, 실행 취소, 세 게임 해제 및 원본 보존을 확인했다. Mac에서도 세 게임 해제와 3→4를 확인했지만 노드 ID 상한 때문에 Undo 후 Modified가 유지돼 파일 바이트·Redo로 판정 절차를 수정했다.
- 04:40. 6단계. 두 OS 임시 창에서 게임을 세 번 실행해 각각 세 월드 해제, 한 틱, 재시작·복귀를 확인했다. Windows 31 보고서 PASS. Mac은 Undo 뒤 ID 상한을 유지하는 기존 규칙을 반영하도록 검사 기준을 수정했고 키보드 입력 검사와 프로젝트 전용 호스트 빌드를 재검증 중이다. [7단계 계약](gameplay.ko.md)을 작성했다.
- 04:50. 6단계. Mac AppKit 검사 88에서 D·Space 누름/해제와 47→48, 실행 실패 복구, 세 게임 해제 및 파일 바이트·Redo 보존 통과. `--with-game --play`에 해당하는 프로젝트별 Mac 앱으로 1420×789의 2D 120Hz 600틱과 3D 60Hz 300틱을 실행하고 AppExit 뒤 편집 복귀를 확인했다. WinUI 31은 27→28과 세 실행의 해제 통과. Windows 전용 2D 앱 빌드와 7단계 [삼각형 지형 경로 8건](../../crates/rnkit-game-navigation/tests/walk.rs), [행동 트리 5건](../../crates/rnkit-game-ai/tests/trees.rs) 통과.
- 04:54. 7단계. [방출 설정](../../crates/rnkit-particles/src/effect.rs)과 실행 상태를 분리하고 직렬화·공간 분포·시드·예산·재시작을 구현 중이다. 6단계 프로젝트 Mac 실창 2D 600틱/3D 300틱, WinUI 검사, 내비게이션 메시 8건과 행동 트리 5건 결과는 위 기록 참조.
- 05:01. 7단계. [프리셋](../../crates/rnkit-particles/src/effect.rs)과 [씬 검사](../../crates/rnkit-game-scene/tests/effect.rs)를 추가했다. 저장 JSON의 고정소수 값이 다시 열 때 마지막 자리에서 달라져 float_roundtrip을 켰다. effect-4.log의 데이터 검사 38건 통과. Windows 60의 별도 검사 창 32에서 한 틱 27→28, 앱 세 번 해제 54·26·25틱, 원본 바이트 유지 통과. [HUD 계약](gameplay.ko.md#hud의-편집실행-계약)을 적었다.
- 05:09. 7단계. [씬 런타임과 프리셋](../../crates/rnkit-game/src/playback/effects.rs), [3D 묶음 표시](../../crates/rnkit-game/src/scene_render/particles.rs), Studio 편집 폼·템플릿을 연결했다. presenter-effects-2에서 95건 통과·7건 별도 검사. Mac 창 93 기존 편집, 창 94·95 임시 프로젝트에서 2D 600틱과 3D 300틱, 입자 268·272개와 해제 확인. [HUD 계층과 입력](../../crates/rnkit-game-ui/src/tree.rs)은 widgets-1의 9건 통과. Cargo 트리에서 씬 데이터 단독 빌드에 Bevy 없음. WinUI 60 전용 2D 프로젝트 빌드 성공, 61은 파티클 검사 중.
- 05:12. 05:11 사용자 지시 반영. DX를 별도 마무리 항목으로 미루지 않는다. UI는 역할별 한 번 추가, 기본값, 이름과 타입으로 입력 받기, 제한값과 고칠 위치 안내, 새 프로젝트 실행까지 검증한다.
- 05:19. 7단계. [SDK에서 이름으로 버튼 연결과 편집 흐름](gameplay.ko.md#studio에서-버튼-하나로-시작하기), [Studio 프리셋·이동·리사이즈](../../tools/rnkit-studio/src/hud.rs), 초기 배치·안전 영역·키보드·다중 포인터·고급 속성, 3D 패키징 자동 오버레이를 구현했다. presenter-effects-6 101건 통과·7건 별도 검사, widgets-2 자산·도구 등 61건, widgets-4 11건, widgets-cli-1 24건 통과. 신규 프로젝트에서 버튼 코드와 시각 결과를 확인 중이다.
- 05:22. 7단계. Mac Studio 창 96·97에서 새 2D/3D 프로젝트 모두 120Hz 시뮬레이션 600틱, 각각 32/31틱에 앱 내부 포인터의 클릭 한 번과 Started, 1 event, 해제를 확인했다. [실행 기록](results/studio-linked-mac.json). 두 번째부터 적용한 120Hz에 맞춰 이전 3D 60Hz 검사식의 기대 틱을 300에서 600으로 바로잡았다. 98 기존 폼도 통과. Windows 62 테스트 통과, 전용 호스트 빌드 중. 8단계 서버 계약을 기록했다.
- 05:25. 8단계. GameServer에 시간·입력·배치 상태·재접속을 연결했다. 서버의 시계·입력 검사 5개 통과. Windows 갱신 62, WinUI 확인 33의 2D·3D, 회전, 컴포넌트 변경과 저장·복구, 34의 한 틱(26→27)·월드 3개 해제·원본 유지가 통과했다.
- 05:29. 8단계. 로컬 전송과 플레이어 입력 적용에 맥에서 실제 UDP 두 연결·재접속·만료·정원·오류 격리 등 17개 검사 통과. Windows 63 검증 중. 엔진을 앱과 서버에서 같은 이름으로 쓰고 서버에 렌더러가 따라오지 않는 프로젝트 생성 경로를 작업한다.
- 05:36. 8단계. Windows 63 서버 통과. 서버 점검, 프로젝트 생성·실행에 멀티플레이를 붙였다. 맥 새 프로젝트 두 개로 60/120Hz, 2초 240/480개 입력과 83개 스냅샷씩, 한 명 재접속과 종료·잔여 0을 확인했다. cargo tree로 두 서버의 wgpu, winit, bevy_render, bevy_window 부재를 확인했다. Studio 빌드·실행과 Windows 64 검증 진행 중.
- 05:45. 8단계. CLI 27개·네트워크 19개 통과. [Studio 연결 캐시](../../tools/rnkit/src/game/linked.rs)로 새 2D·3D 프로젝트의 두 번째 빌드는 2.03~2.26초, 재컴파일 0건. 가려진 창의 틱이 멈추는 것을 확인하고 검사 창을 분할했다. 맥 Studio 두 창에서 양측 2D·3D 좌표 일치, 월드 해제, 서버 접속 0 확인. 3D 120Hz 서버가 밀려 입력 6개 거부한 원인은 대기열 포화였다. 연속 중립 입력 합치기를 프로젝트가 선택하면 12→3개, 거절 6→0개를 관측했다. [좁은 창 패널](../../tools/rnkit-studio/src/ui/layout.rs)과 프로파일러 진행 중.
- 05:55. 8단계. 맥 두 창 2D와 3D 모두 910pt 실제 너비로 정지 버튼까지 표시, 실시간 동기화 일치, 거절 0 및 최대 대기 2개씩 측정 결과. Windows 65 새 2D·3D 서버와 연결 실행 검사, 66 WinUI 35 재시작과 정지·해제 통과. [프로파일러 계약](quality.ko.md#9-8단계-라이브-프로파일러-계약)과 [측정](../../crates/rnkit-game/src/measure/live.rs), [Studio UI](../../tools/rnkit-studio/src/ui/profiler.rs) 구현, 15개 검사 통과. 앱에서 내보내기 검사를 진행한다.
- 06:02. 8단계. 맥 100·101 두 기록 240프레임씩에서 마지막 틱 157·158을 확인했다. [CLI](../../tools/rnkit/src/game/trace.rs) `game report --latest --previous`의 JSON·CSV·p95 초과 종료를 검증했다. [Windows 68](../../tools/rnkit-studio/examples/window/winui.rs)에서 저장 의존성의 타깃 범위를 바로잡고 네이티브 창 36번이 230프레임, 틱 95→96, 세 월드 해제와 원본 보존을 통과했다. Mac·Windows CLI 각 30개, Mac 프로파일러 15개·게임과 Studio 103개(별도 7개 제외)·UDP 21개 통과. 크기 변경 시 해상도 분리와 UDP 누적 수신 시 최종 상태만 반영하도록 수정.
- 06:08. 8단계. [새 프로젝트 안내](../../tools/rnkit/src/game/project.md.in), 두 명 접속, [프로파일러](quality.ko.md#studio에서-느린-구간-찾기)를 연결했다. Mac 102번에서 QA가 읽기 중 창 크기를 바꿔 재진입해 종료됐다. 검사에서 필요한 값만 복사해 네이티브 호출 전에 읽기를 해제했다. 103·104는 비활성 창에서 키보드 검사 실패, 105에서 `--runtime --narrow --pointer-only`로 880×620 전환·두 패널 복원 통과. 전경 키보드는 99~102에서 확인했다. [9단계 씬 갱신 계약](runtime.ko.md#9단계-씬-갱신과-비용-계약)을 추가했다.
- 06:14. 9단계. [부모 우선 변환 갱신](../../crates/rnkit-game/src/playback.rs)과 [HUD 가림 판정](../../crates/rnkit-game-ui/src/occlusion.rs)을 변경하고 [씬](results/scene-motion-m1.json)·[HUD](results/hud-layout-m1.json) A/B 4쌍을 기록했다. 4,096개 중 64개 이동 86.66→4.83μs, 1,024개 HUD 드래그 997.7→32.1μs. 사용자 시스템 전체 관찰 경로와 60/120Hz 동등성, 1,024개까지 가림·클립·부분 겹침 대조 통과. Windows 69에서 2D 생성·서버·연결 검사와 3D 생성·서버·WinUI 호스트 빌드, 70에서 이전 실행 파일 준비. 71에서 Windows 새 버전 비교 중.
- 06:18. 9단계. Windows 71에서 씬 17개 검사와 HUD 검사, 70/71 CPU 비용 비교 4쌍을 실행했다. [9단계 개발자 진단과 패키지](quality.ko.md#10-9단계-개발자-진단과-패키지) 기준에 맞춰 CLI와 패키징의 검사 코드를 통합하는 중이다.
- 06:22. 9단계. `rnkit game doctor`는 앱 Cargo 의존성과 패키지 설정·임시 에셋·타깃·도구를 진단한다. [경로를 고치고 다시 검사하는 방법](quality.ko.md#프로젝트-진단)과 [Mac·Windows 비교](quality.ko.md#cpu-비용-비교)를 기록했다. 빌드 도구 Mac 22, Windows 21, CLI 게임 31 통과. 맥 쪽 대상 4개와 Windows 네이티브 확인, 맥의 Windows 교차 설정 누락을 보고했다. 사본에서 씬 이름 변경과 복구를 확인했다.
- 06:31. 9단계. Windows 72와 맥에서 기존 생성 프로젝트의 2D·3D 독립 패키지를 빌드했다. [게임 실행 기능 선택](content.ko.md#13-저장한-씬에서-실행하기)의 CLI 33, 도구 23, 신규 프로젝트 2D 1·3D 2개 검사 통과. 3D 기본 트리에서 2D 미포함과 HUD 사용 시 셰이더 패치 포함 확인. [씬 이름과 이동 예약](runtime.ko.md#저장한-노드를-찾아-게임에서-움직이기)의 씬 24개와 SDK 재생 17개 통과. 150개 혼합 계층을 96틱 동안 전체 관찰과 대조했다. 신규 3D HUD·오디오 개발 및 iOS 시뮬레이터용 빌드는 진행 중이다.
- 06:40. 9단계. Studio Copy Rust와 생성한 게임의 실행을 검증했다. 새 2D와 3D의 HUD를 포함한 맥 실행은 240프레임씩 Metal 화면이 변했고 3D 무음 WAV는 CoreAudio 출력을 열었다. 9개 오브젝트의 Rust 바인딩으로 독립 프로그램 컴파일과 동일 ID 확인. 창 종료 이벤트, 좁은 창과 모바일 검증을 진행한다.
- 06:46. 9단계. 맥 880×620·Windows WinUI의 Copy Rust 중앙 적중과 게임 월드 3회 해제 확인. iOS 26.2 시뮬레이터의 3D HUD·오디오 QA 앱은 일반·화면 비교 성공, --render-stats 때만 종료. LLDB로 CAMetalDrawable addPresentedHandler: 미지원 재현, vendor/game/wgpu-hal에 실제 두 셀렉터 검사 반영. 맥·시뮬레이터 재빌드, 실패 진단과 Android 검증이 다음이다.
- 06:54. 9단계. iOS 26.2 시뮬레이터에서 --render-stats --verify-motion 수정 후 2D 240회 측정·130표본 변화·표시 시각 미지원 확인. Windows 2D GTX 1660 SUPER Vulkan 330회 중 화면 변화와 종료 확인. ScenePlayer::move_by, F5/일반 Studio Game setup, 새 씬 테스트에 ProjectScene::update 연결, 개발자 가이드 실제 실행 검사 추가. 3D 시뮬레이터·Windows, 새 안내 창, 2D·3D 가이드 검사와 Android가 다음이다.
- 07:01. 9단계. iOS 시뮬레이터의 Metal 표시 예외 수정 후 2D·3D 모두 계측 240회와 화면 비교 성공. 새 프로젝트 README를 그대로 컴파일해 이동·클릭 각 한 번, 60·120틱 확인. 현재 폴더에서 game test, server --check와 두 명 재연결 확인. SceneTest와 F5·Game setup을 맥·WinUI에서 검증하고 Android QA를 진행한다.
- 07:05. 9단계. 두 데스크톱에서 SceneTest의 입력·이벤트·리사이즈 4건, 생성된 2D·3D README를 따르는 테스트(game::guide_check, 66.74초)가 맥에서 통과. Windows GTX 1660 SUPER로 3D HUD·오디오 패키지 330프레임, 176/92160표본 변화와 종료 확인. 7단계의 AI·이동을 9단계 편집 도구에 연결할 계약을 gameplay.ko.md에서 확인한다.
- 07:18. 9단계. Game setup·Copy command 확인과 화면 방향을 맥 880×620과 WinUI 모두 통과. WinUI 프로젝트 실행 월드 3개 종료·원본 보존, 한 틱 진행(92→93) 확인. 맥·Windows와 iOS 시뮬레이터 기록은 results/project-dx-*.json. 순찰 경로·씬 검사 43건, playback 25건 통과. Android 36 3D 측정 44.1회/초·120.16틱, 별도 해상도 비교 중. Studio의 이동 경로·경유점 배치와 프로젝트 잠금 파일 복구 확인이 다음이다.
- 07:27. 9단계. 순찰·경유점 편집, AppKit 110번에서 Create 페이지 2→1·4점 저장·재생·Pause·중지·2D·Undo 확인. 편집·SDK 최적화 빌드 122건 통과 8건 분리. Android 2D 59.48회/초·3D 44.10회/초, 레이어 별도 측정 2D 59.96~60.00·3D 46.61~49.54. WinUI 업데이트 76 검증과 Inspector의 이동 설정·경로 이름 표시, SDK 의존 변경 진단을 이어 간다.
- 07:37. 9단계. 순찰에서 개체 없는 경로를 재편집하도록 하고 부동소수점 누적으로 60틱 도착이 늦던 현상을 수정했다. 주기 5종과 좌표 크기 3종, 순간이동·물리 조향 회귀 통과. Mac AppKit 112와 113(880×620)에서 경로·Loop·Target을 지정하고 4점 저장, Undo/Redo·재생·중지 확인. 77차 WinUI 빌드와 43번 생성·복구 통과. 입력 2D 예전 프로젝트에서 `doctor --json`, `game test`가 잠금 충돌을 알리고 `game sync --offline` 뒤 진단·재실행·멱등 검사를 통과. CLI 36건, doctor 6건 통과. Android GPU 구간 2D 4개, 3D 9개 기록 후 읽기 전용 5584 종료. Windows 78차 경로 선택 검사와 512·2048개 순찰 계측, iOS 기기용 무서명 3D 번들 진행 중.
- 07:46. 9단계. [순찰 제작 가이드](studio.ko.md#씬에서-순찰-경로-만들기), [화면 측정](quality.ko.md#생성-프로젝트를-네-환경에서-실행한-결과)과 [공유 경로 성능](quality.ko.md#경로를-공유하는-개체의-cpu-비용) 기록. WinUI 44번에서 경로만 후보로 표시, Target과 Loop 변경, Undo 3회와 원본 확인. 2,048개 순찰·관찰 고정 틱+화면 보간 CPU p95는 맥 259.4→237.3µs, Windows 428.1→371.9µs. 4회 교대 순서. 서로 다른 부모 적용 테스트 통과. iOS 3D QA ARM64 번들 서명 없이 확인. 선택한 개체의 현재 로컬 변환과 순찰 상태를 원본과 분리해 읽는 Inspector를 제작·검사한다.
- 07:52. 9단계. 선택한 개체의 실제 변환과 순찰 상태를 편집기 값과 분리해 표시했다. 맥 114번 104→105틱, WinUI 45번 72→73틱과 원본 보존 확인. iOS 기기용 2D·3D .qa 앱 arm64와 Info.plist 검사, 서명·기기 실행은 하지 않음. 이름·#ID로 부모를 찾는 선택창을 만들고 최적화 빌드 128건 통과 9건 분리. 두 데스크톱 조작 검사와 문서·가이드 검증을 이어 간다.
- 07:59. 9단계. 부모 선택과 Undo를 AppKit 116·117 및 WinUI 46에서 확인. 큰 창 75→76, 좁은 창 77→78틱. 원본 보존, 잘못된 기울임 취소·Redo와 합쳐 129건 통과 9건 분리. 재생 중 Inspector·하단·Timeline의 틱을 공통 샘플로 바꿨다. Sunward 잠금 파일을 sync --offline으로 갱신해 --check, 2D·3D 생성 문서 실사용 3번 통과. [화면](studio.ko.md#부모-바꾸기) 기록.
- 08:05. 9단계. Sprite2D, SpritePlayback과 프레임·클릭·프리팹 경로, 누락·잘못된 이미지 종류 및 모바일 축소 후 격자 검사를 추가했다. scene 30건, compiler 12건 및 SDK 무기본기능 18건 통과. WinUI 47은 재생 중 하단과 Inspector의 틱 일치까지 확인했다. 텍스처와 단색 도형의 순서를 지키는 2D 묶음과 핸들 검사를 진행한다.
- 08:18. 9단계. 그림과 벡터 순서를 보존하는 Draw2D, 프로젝트 교체 작업자 및 패키지 ImageBank와 템플릿을 연결했다. sprite-review3 141건 통과, 9건 별도. 2D 500회 해제에서 활성 메시 매회 0, 100→500회 인덱스 용량 일정. WinUI 48 컴포넌트와 49 실제 프로젝트 3개 월드 해제도 통과(스프라이트 이전). 이미지 등록과 배치·교체 및 시트 편집을 Inspector와 Project 브라우저에 연결한다.
- 08:24. 9단계. sprite-review4 143건 통과, GPU·부하 등 9건 분리. Project의 Add image, Place, Assign, type:image 검색과 Inspector의 Playback/고급 설정 및 재생 칸, 늦은 선택 변경 거부까지 연결했다. studio-sprites-metal1에서 실제 Metal RGBA 4색, 9→10틱 전환과 좌우 반전, 선택 해제 거부 확인. 새 2D 앱 test 통과 후 run 빌드 중. 다음은 AppKit과 WinUI 조작 및 번들·예산 사전검사.
- 08:30. 9단계. Windows workflow84 42건, DirectX 12 GTX 1660 SUPER 라이브러리 GPU85의 시트상태 3가지 픽셀이 Mac Metal과 일치. WinUI 50(22→23), AppKit 118·119(45→46, 48→49)에서 Place → Assign → Undo/Redo → Ping-pong → 저장 → Play/Step → Stop과 최종 씬 확인. sprite-review5 144통과 10분리, AssetPlugin에서 500회 매회 교체·해제 후 이미지/재질/메시 0. sprite-assets5 44통과 1분리. sprite-one으로 run, doctor, macOS 앱 패키징 완료. 다음은 패키지 애니메이션과 Project/Inspector 피드백 개선.
- 08:38. 9단계 제작 도구에서 4단계 물리를 연결한다. 2D/3D 씬 파일 하나로 Studio, ScenePlayer와 생성된 앱에서 강체·충돌·센서를 설정하고 관찰할 수 있도록 한다. [물리 컴포넌트 계약](runtime.ko.md#씬-강체와-충돌)을 기준으로 한다. 스프라이트는 Mac 145통과 10분리, 생성한 2D 앱 --check와 --with-game --check에서 각 1개·4096바이트 및 실제 120틱 확인, 단일 이미지 앱 OS 119.06fps. 편집 시 기존 GPU 핸들 보존과 저장소 lock 동기화 확인. 물리 도입 전 검증과 구분.
- 08:43. 9단계 제작 도구. 2D와 3D 물리 설정 Body와 메타데이터, 스프라이트 재사용 후 WinUI 51(22→23틱) 확인. 씬 컴포넌트 검증을 통과시키고 ScenePlayer의 고정 틱에 두 Rapier 월드를 연결하는 중. 런타임 계약의 씬 강체와 충돌 절을 따른다.
- 08:46. 9단계 제작 도구. ScenePlayer 물리 연결을 마치고 Mac에서 새 씬 물리 4개와 기존 Rapier 3개 통과. 60·120틱 양쪽에서 2D/3D 분리, 낙하·멈춤·충격·센서·재시작과 부모 변환 복구 확인. 다음은 키네마틱 이동과 이미지 맞춤, 이벤트 한도 및 빌드 시 기능 선택, Studio Inspector 연결.
- 08:52. 9단계 제작 도구. Mac 씬 물리 7개 및 2D 단독·3D 단독·물리 미포함, 기존 플레이백, asset compiler와 game-build 38개, CLI 36개 통과. 고정 바닥·공 프리셋, Inspector, 편집·일시정지 윤곽과 마지막 충돌을 붙이고 Studio 워크플로 및 Windows 87 빌드 진행 중. 앱은 저장 씬과 패키지에서 차원별 기능 선택. 다음은 네이티브 창 검증과 프로젝트 실행.
- 09:02. 9단계 성능. 4,096개 씬에서 고정 충돌체 ECS 재동기화를 줄였다. Mac에서 새 검사 포함 8개와 CPU 실험 통과. 저장 씬 분석 시 2D와 3D 각각 해당 백엔드만 선택하고 초기 프로젝트의 Rapier 미포함 확인. AppKit과 WinUI 빌드, 새 템플릿의 README 테스트 실행 중. 빌드가 끝나면 같은 조건으로 비교 측정.
- 09:05. 9단계. 새 템플릿 2D README의 ball_lands_on_floor와 기본 1초 test 통과. headless Studio 46개, 두 차원 각 32쌍의 월드 1만 회 해제. Mac의 1천~1만 회 Rust 할당 잔량과 RSS를 quality 문서에 기록한다. Mac과 Windows 새 네이티브 빌드 후 --bodies 및 기존 --patrol·--components 조작, 3D CLI 검증 남음.
- 09:13. 9단계 물리 제작. AppKit 창 121(3D)·122(좁은 2D) 프리셋·Undo·Capsule·저장·Play에서 82틱 충돌과 Pause·Step·Stop 통과, 시작 위치 유지. 4,096개 고정 동기화 개선과 1만 회 해제 결과는 quality 문서. 남은 Windows 88 조작, 두 앱 패키지와 부하 측정 후 3D GLB 연결.
- 09:16. AppKit 123~126 순찰·컴포넌트·스프라이트·프로젝트 재실행을 새 물리 UI와 함께 회귀 확인했다. 접촉 실험에서 센서가 겹친 틱 p95 723.0→337.5µs. content 문서에 3D 모델 계약을 추가했다. 다음은 원본·번들 공통 검사와 제작 데이터다.
- 09:31. Windows 전용 WinUI 검사 52·53에서 2D/3D 각각 82틱에 접촉, 한 틱 전진과 Stop 후 저장된 시작 자세 통과. 물리 5회와 1만 회 해제 결과는 results/scene-physics-windows.json. GLB 설정 3개, 가져오기 검사 4개, 캐시 재검증과 선택·시계·충돌체 3개 통과. 다음은 Bevy 렌더러·Studio·앱 연동이며 Mac 2D 앱 첫 실행은 동시 빌드 중이라 재측정한다.
- 09:44. 9단계 GLB. Mac 3D 실제 로더·두 클립·복원·교체 실패·해제는 tests/scene_models_3d.rs 두 검사 통과(기존 최적화 3D 의존성에 직접 링크). Studio 뷰포트에 로더 연결. Mac 2D·3D 패키지 카운터 2개 물체·충돌 1·누락 0. 다음은 Studio Project에서 GLB 등록·배치·Assign과 이름 선택 UI, 조작과 GPU 검증.
- 09:55. 9단계 3D 모델 제작. tools/rnkit-studio의 Project → Add asset, Place·Assign, Inspector 장면·클립 이름 목록과 Play의 Clip·Time, --check, doctor 연결. Mac studio-models-desktop-1 129건 통과, 분리 검사의 Metal GPU 4건 통과(model-gpu-mac3). 첫 검사에서 자유 비율에 기기 프레임을 요구한 검사를 Rig::lens로 수정. Lift(200,56), Slide(289,145), 처음으로 되감기(200,145). 다음은 AppKit과 WinUI 창, 패키지에서 모델만 재생, 500회 해제 확인. 물리 패키지 실측은 results/project-physics-macos.json.
- 10:02. 9단계 모델 수명. AppKit 실제 창 studio-window127에서 교체·Undo·Redo·Slide·저장·Play·42→43틱·Stop 성공. 검사 화면은 screenshots/studio-model-3d.webp. 500회당 76 B 할당 500건이 남는 경로를 역추적해 WorldInstanceSpawner의 빈 인스턴스 집합을 streaming/models/loader.rs에서 게시 성공 후 해제한다. Mac 수정 후 500회 할당 수 16,503→16,503, 1만 회 16,510→16,511. 메시·재질·클립·그래프 매번 0. 임시 작업 폴더의 model-3d는 모델 하나만 두고 --check 120틱 통과. 다음은 WinUI/DX12, Mac 앱 패키지와 긴 클립/소스 오류 복구.
- 10:09. 9단계. Windows update90 GLB WinUI 전용 창 55단계 24→25틱과 저장 확인. Mac 창 127, 128(좁음) 통과. Studio viewport/clock.rs 60Hz 짧은 입력 보존 2검사 추가 18통과. CLI에서 build --target desktop 및 profile --target macos/windows 별칭 추가 37통과. Mac model-3d 패키지 1회 모델 단독 재생 120.01틱 113.37fps. 다음 GLB 검증 기록 정리 및 조작·추적 카메라 설계.
- 10:12. 9단계. 모델 1만 회·GPU 검사 Windows와 Mac, macOS 앱 모델 1개 실제 표시 112.11~116.09fps 3회, doctor 2D 안내와 desktop 별칭 확인. [수명·재생 검증](quality.ko.md#3d-모델-열기-닫기와-재생-검증)과 results/project-model-macos.json 등 기록. 다음 씬 캐릭터 컴포넌트와 물리 시스템 연결.
- 10:21. 9단계. rnkit-game-scene의 Character + Body 부착과 카탈로그, rnkit-game ScenePlayer::character, queue_character, follow_camera, 물리 단계 연동. API with_box / with_ball / with_capsule. macOS에서 scene-character-3, character-tick-5 7개와 physics-character-1 4개 통과. 3D 착지 뒤 20틱에 걸쳐 총 6.3cm 누적 침하하는 경로는 발밑 반구 접촉 보정 후 7·30·100m 영역 60·120틱 5초간 2mm 이내. Windows update91 검사 중. 다음 HUD 포인터 소유권과 Studio 카메라 연동.
- 10:33. 9단계. Studio 편집 모델, Create → Add player and floor · Make player from selection, 플레이어 복제와 Inspector, 디바이스 키와 HUD 포인터 분리, 새 앱 템플릿 추적 연결. Mac studio-character-4 51개, character-hud1 19+7 통과. Windows update91 SDK 통과. 다음 Mac·WinUI 실제 창 캐릭터 재생 검증과 앱 패키지 및 문서.
- 10:42. 9단계 DX. 게임 SDK Edit::add_player_and_floor와 Studio, rnkit game init --player가 같은 presets/player-{2d,3d}.scene 사용. Mac 실제 창 #129·130·131·132(좁은 창) 2D·3D 이동·점프·저장·복원 통과. WinUI #56·57 버튼·접지 통과. Mac CLI 38개, 씬 6개, doctor 8개, 컴파일러 13개. 다음 실제 창 Windows 키 검증과 SDK 패키지 실행.
- 10:43. 9단계 입력·제작 도구. [가상 스틱 설계](gameplay.ko.md#씬-가상-스틱과-터치-조작) 기록. 다음 SDK와 UI, Studio와 앱에 연결. Windows update93에는 --player·진단·테스트 창 전용 키 경로 포함.
- 10:47. 9단계. Windows WinUI 실제 키 입력을 검사 창 안에서만 전달해 D와 Space 확인. #58 3D 1.17m·점프 t24 착지 t103, #59 2D 1.15m·점프 t23 착지 t97, 양쪽 Step t132→133 및 저장 파일 복원 확인. WidgetKind::Stick와 멀티포인터 UI 검사 14개 통과. Mac 2D 시작 프로젝트 README 이동·점프·착지 통과.
- 10:56. 9단계 터치 조작. WidgetKind::Stick, Edit::add_touch_controls, 스틱 입력과 HUD 종료 틱 처리, 버튼 이름 선택, --player --touch, Studio와 doctor 진단. Mac 실제 120틱 2D·3D 새 프로젝트 README 이동 점프 착지 각 2개 통과. 60틱 두 프로젝트 --check 접지, touch-control-1 19+8+9, UI 14개, studio-touch-2 workflow 44개. WinUI #60 3D D/Space와 터치 UI 추가 및 저장·재생·복원. 다음 2DㆍMac 실제 창과 모바일 앱 패키지.
- 10:58. 9단계. Windows #60 3D 및 #61 2D Play D·Space t22→101/96 이동 1.17/1.15m, t132→133 Step. 실제 창에서 터치 추가와 저장 후 재생 검증 완료. 다음 macOS 네이티브 창, 앱·모바일 패키지 검증.
- 11:01. 9단계. AppKit #134 2D·#135 3D·#136 880×620 2D 실제 조작·저장 및 재생 후 live tick 30 확인. 스틱 입력 후 화면 회전과 암시적 탭 방지 검사 중. Studio 조작 화면은 studio.ko.md에 첨부.
- 11:03. 8·9단계. CLI 120Hz --player --touch 2D·3D 생성·doctor·studio --check 모두 성공. 가상 스틱·회전 필터 37개 검사. 한 파일에서 SceneTest와 패키지의 고정 틱 입력을 재생하도록 quality.ko.md에 계약과 한도 기록. 다음 입력 검증 및 측정 통합.
- 11:11. 8·9단계. rnkit-game-inspect/src/script.rs, rnkit-game/src/scene/replay.rs, SceneTest::play_input, profile --input-script, --player의 checks/walk.input.json 추가. 세로/가로별 2D·3D 두 손가락 9틱 점프 17틱 위치 일치. 새 Mac 2D 앱 3회 플레이 119.99~120.01ticks/s, OS 112.12~114.71fps, 점프 t631·착지 t705. 다음 Windows·Mac 3D 및 모바일 패키지와 보고서 검증.
- 11:20. 8·9단계. Mac 3D OS 115.06~118.31fps. iOS 26.2 sim 2D 스틱 32건·t871 점프→945 착지, 120.14 ticks/s. 플레이어 프로젝트 README 전체 2D·3D 6검사 통과. 보고서 입력 재생 탭에서 271틱으로 이동과 320~1440px 오프라인 조작 확인. Windows 97과 iOS sim 3D 빌드 중. 다음 Studio Run game 입력 메뉴, 모바일 검증 및 증빙 정리.
- 11:27. 8·9단계. iOS sim 3D 완료. Studio에서 Input → Replay input, Live input과 중단 처리 구현, 첫 컴파일 통과. 실제 창 검증과 Windows 대화형 세션 재검사.
- 11:40. 8·9단계. AppKit 1420/880px에서 잘못된 입력→재선택·일시정지·한 틱·프로파일러 전환·재시작·직접 조작·종료·Undo 통과. Windows 로그인 세션은 Vulkan 2D·3D 각 3회 165.01~165.04 updates/s, 점프·착지 확인. SwiftShader는 108초 시간 초과. 다음은 [QA 재사용](quality.ko.md#같은-빌드에서-입력만-바꿔-다시-측정) 후 Android 호스트 GPU와 WinUI 재검사.
- 11:50. 8·9단계. [2D와 3D 입력 재현 26회](quality.ko.md#같은-입력을-재생한-2d3d-실측), Android GPU 별도 4회, Windows WinUI에서 입력 대조·6개 월드 해제, Mac 1420/880px 확인. 도구 `--reuse-build`, `game report --latest` 결과와 스크립트 사본 검증. Mac CLI 98검사 통과, 별도 Android 패키징 검사 완료. 휴대폰 실기기와 에뮬레이터 3D 60Hz 미달 과제는 유지.
- 11:54. 9단계. 타일맵과 충돌 병합, 브러시와 저장을 기존 Level과 독립적인 rnkit_game::scene 공개 경로로 구현한다. 먼저 음수 좌표, 셀 경계, 도형 병합과 시트 자원 제한 검증.
- 11:58. 9단계. [타일맵 설계](content.ko.md#2d-타일맵-제작-계약), `rnkit-game-scene/src/tile`의 희소 청크·시트·붓·병합·문서와 충돌 검증. `cargo test --locked --profile play -p rnkit-game-scene` 51건 통과(신규 8). 다음은 런타임과 카메라, 물리, Studio 편집 경로.
- 12:04. 9단계. `rnkit_game::scene::{TileMap2D,TileProjection}`와 `ScenePlayer::edit_tiles`, 시트 배치와 가시 청크 표시, Rapier 지형과 캐릭터 근처 형상 질의. Mac `target/tile-play3.log` 7건 통과. 원점과 반사·부모·구멍, 60/120Hz 다음 틱 복구, 잠든 물체와 1,048,575칸 축소 경로 검증. Windows 100 및 Mac 전체 회귀와 Studio 편집을 연결한다.
- 12:15. 9단계. Studio `Editor::add_tilemap`, `TileAction`과 임시 획, Inspector·도구 단축키·그림을 보여 주는 뷰포트 팔레트, `Hover` 단일 최신값. Windows 데스크톱 처음 SDK 회귀 100 성공. Mac `target/tile-play4.log` 151건·10별도, 다음 편집기 `target/tile-play10.log` 56건 통과. 다음은 AppKit과 WinUI로 기본 팔레트·시트 연결·취소·저장·Play 실창 검증.
- 12:21. 9단계. Inspector·팔레트·시트·자동 충돌 AppKit 일반 143과 좁은 창 144·145 통과. [실제 화면](screenshots/studio-tilemap.webp). WinUI 101 확인과 이미지 설정·패키징, 청크 스트리밍 실측을 진행한다.
- 12:24. 9단계. Windows 전용 작업본 SDK 101과 WinUI 로그인 화면 `--tiles` 63에서 타일 획·시트·충돌 병합·저장·실행 통과. QA 입력은 WinUI 실제 컨트롤과 전용 포인터 주입을 함께 쓴다. Mac `target/tile-play11.log` 137 통과 7 제외, `target/tile-play12.log` 새 패키지 회귀 1 통과. `Project::prepare_sprite`와 `Editor::place_image`, 기존 로드 정보로 픽셀보다 큰 격자 변경을 커밋 전에 차단한다. 5개 플랫폼 설정 × 두 번씩 공통 시트 1개, 숨은 레이어와 모바일 축소 실패 시 기존 산출물 유지 검증. 다음은 프로젝트 프로파일러 타일 카운터와 청크 파일. 
- 12:26. 9단계. 프로파일러의 타일·청크·충돌 통계와 최대 32개 지표. 기존 16개 도구와의 차이는 [품질 문서](quality.ko.md#게임-고유의-수치-추가하기)에 적었다. `target/tiles-headless1.log` SDK·Studio 기본 기능 해제 검사 통과. [타일 파일·요청·활성화 계약](content.ko.md#큰-타일맵을-파일에서-읽는-계약)에 따라 일반 씬은 현행으로 유지하고 큰 시각 레이어의 선택적 파일 스트리밍을 추가한다.
- 12:30. 9단계. SDK `tile/archive`와 `bundle::DataReader` 색인·영역 로드·패키지 부분 접근, `TileArchiveBuilder`와 빈 레이어 템플릿. `target/tiles-asset1.log` 7 통과, `target/tile-play13.log` 회귀 153 통과 7 제외, `target/tile-scene5.log` 56 통과. 12,288청크를 저장한 파일에서 4,096청크만 읽기, 손상·좌표 끝·손실 없는 캐시, 초과 시 유지 확인. 디스크가 1 GiB 미만이라 이 세션 테스트 산출물과 교체되는 중간물 694 MiB 정리. 다음은 작업자, SDK 연결과 프로젝트 경로.
- 12:41. 9단계. `TileStream` 단일 로더·취소·실패 재시도·종료와 `ScenePlayer::stream_visible_tiles` 연결. `target/tile-scene7.log` 58, `target/tile-play14.log` 8, Windows 102 SDK·Studio 통과. `rnkit game tiles` 레이어 목록, 선택, 페이지 합치기, 파일 교체와 컴파일러 `.rntiles` 데이터의 이미지 연결·부분 읽기, Mac `target/tiles-export2.log` 49 통과 1 제외. 직접 CLI에서 두 페이지를 이름과 ID로 내보내고 바이트 일치·기존 파일 보존 확인. Mac 세션 테스트 실행 파일·빌드 메타데이터 478MiB 추가 정리.
- 12:41. 9단계. 백만 칸 `terrain_costs` 첫 기준 `target/tile-play15.log`, Windows `win-terrain-103.log`. 행마다 16비트 충돌 마스크를 보관하고 `collision_rectangles`가 연속 구간을 방문한다. Mac 첫 p95 1744→163µs. 전체 지도 표시 비용은 `Draw2D::quad_batch`와 가득 찬 청크 축약을 추가해 검증 중이다.
- 12:48. 9단계. [워크플로](tiles.ko.md) 두 Rust 조각을 별도 Mac 실행 파일로 컴파일해 `guide_ok tiles=512 chunks=2` 확인. [측정](quality.ko.md#큰-타일맵-측정)은 Mac 15/18, Windows 103/105 교차 네 쌍, `docs/game/results/terrain.json`. Mac `target/tile-play19.log` 백만 칸 중 최악의 교차 시트에서 드래그 확정 p50 53.15ms, Undo 30.35ms. 다음은 [이력·타일 재사용](content.ko.md#편집-이력과-타일-데이터)과 저장·실행·복구 일치 여부다.
- 12:50. 9단계. Studio 타일 편집 응답 최적화. Windows `win-author-106.log` 교차 타일 백만 칸 확정 p50 82.26ms, Undo 43.47ms. 문서와 편집·실행 경로의 중복 해석을 줄이면서 이력과 검증을 유지한다.
- 12:54. 9단계. `StoredNode`로 변경하지 않은 스냅숏을 이력·자동 복구 사이에 공유하고, `SceneDocument::tilemap`과 `Edit::set_tilemap`을 Studio와 로더에서 사용한다. Clippy `target/tiles-clippy2.log` 경고 없음. 두 기기에서 비용을 재고 [타일 프로젝트 시작](content.ko.md#타일로-시작하는-프로젝트) 옵션을 연결한다.
- 13:02. 9단계. [Studio 편집 이력 측정](quality.ko.md#studio에서-타일을-칠하고-되돌리는-비용) Mac 19/21·Windows 106/108 네 쌍. 교차 백만 칸 확정 p50 4.93/11.67ms, Undo 0.48/0.98ms. `target/tile-scene14.log`, `tile-play22.log`, `tile-play23.log` 원본 수정·저장 길이·재생 복구·모달 키 전환 통과. `--player --tiles [--touch]`, `Edit::add_player_on_tiles`, `Create → Add 2D player on tiles`를 연결했다. `rnkit game tiles`가 새 프로젝트를 28칸 2청크로 읽는다. 다음은 사용자가 코드를 붙여 넣지 않고 직접 실행할 수 있는 이동·착지 검사다.
- 13:08. 9단계 DX. `SceneTest::play_input_with`를 추가했다. 77틱이 지난 뒤 다시 재생하면 관찰자의 9번째 입력은 86틱이다. `target/tile-play24.log` 통과, `tile-start-test2.log` CLI 43개 통과. 새 `--player` 프로젝트에 `tests/walk.rs`를 생성한다. 창 없이 실행하는 검사에서도 기존 템플릿은 렌더러를 컴파일하여 `--headless` 선택 경로를 추가한다.
- 13:17. 9단계 DX. Mac과 Windows 플레이어 네 조합의 헤드리스 입력 재현 통과. 새 템플릿 `scene-source`의 바닥 삭제, 60Hz 입력 오류와 두 복구에서 같은 실행 파일과 수정 시각 확인. 창 기능을 포함한 동일성 검증과 문서화 중.
- 13:22. 9단계 DX. `tools/rnkit/tests/game_check.rs`에서 경로 공백, 저장한 바닥 삭제, 잘못된 주기, 복구와 3D를 실제 CLI로 검사했다. `target/cli-walk1.log` Mac 통과. 생성한 `tests/walk.rs`는 접지 실패와 입력 파일, 게임 코드가 플레이어를 없앤 틱을 안내한다. 장시간의 Cargo 잠금 대기가 조용해서 `source-plan`의 빌드 단계와 대기 사유를 stderr로 보이게 했다. Windows는 기존 검증용 CLI 종료 후 교체 검증 중.
- 13:23. 7·9단계. [타일 경로 설계](gameplay.ko.md#타일-벽을-피하는-2d-경로). SDK의 탐색 상한·오류·반복 질의부터 진행한다. Mac CLI 단위 44개, 경로 공백에서의 2D·3D 통합 재시험 통과. Windows의 4가지 이동 검사에서 주어진 창 기능 켜기·끄기 두 결과 일치.
- 13:32. 7·9단계. `Pathfinder::find_with_limit`, `GridError`, `TileMap2D::navigation`·`navigation_with`·`navigation_with_clearance`, `TileGrid`, `Edit::set_patrol_walls`와 `rnkit.tile_navigation` 씬 연결. `target/grid-test1.log` 20개, `tile-scene17.log` 66개 통과. Windows #113 기준선. Mac 반복 A* 1024² p50 137.604 → 2.8125µs. 첫 비교는 실행 파일이 같아 폐기하고 별도 빌드로 재실행했다. CLI 창 포함 네 조합은 [16회 실행](quality.ko.md#저장한-씬의-이동-검사). 다음은 실행 중 경로 무효화·대기·Studio.
- 13:43. 7·9단계. 두 데스크톱 tile_navigation 5개와 Mac 창 기능 포함 회귀 검사 통과. 14명 4틱, 3명 1회 공유, 벽 삭제 후 다음 틱 갱신. Studio `Avoid tile walls`, 경로 미리보기·문제 표시 연결 후 `--tile-route` 두 네이티브 창 검증 중.
- 13:53. 7·8·9단계. [벽 우회 화면과 작업 순서](studio.ko.md#2d-순찰이-벽을-돌아가게-만들기)와 [검사·계측](quality.ko.md#타일-순찰이-멈추는-원인-확인)을 연결했다. Mac 기본·좁은 AppKit 창과 Windows WinUI `--tile-route`에서 연결, 차단, Undo·Redo, 저장, Play·Pause·Step·Stop을 확인했다. 이후 설정 이름과 미적용 안내를 수정했다. 0.00006 간격의 막힌 경유점을 잘못 처리하는 회귀를 재현하고 같은 칸의 통행 조건을 확인하도록 수정, 재검증 중.
- 13:53. Mac `tile-navscene1`은 내비게이션·씬과 문서 예제 87개, `tile-play31`은 앱·Studio 173개 통과, 성능 검사 등 12개 별도. 0.00006 간격과 문이 닫힌 동일 좌표의 잘못된 도착 처리 수정 확인. `studio --check`에 막힌 첫 개체·벽·경유점과 120틱 집계, 새 템플릿에 `write_counters` 한 줄 반영. Windows 117도 갱신 중.
- 14:06. 8·9단계. 입력 기록과 재생. SDK SceneRunner·SceneTest, v2 17개, 243틱 대조, 일시중지와 읽기·쓰기 복구. AppKit --runtime 일반·좁은 창에서 D와 Space 저장 후 재생, 게임 8회 열고 닫기. 동시 쓰기·재시도·링크 차단 확인. Windows 118 확인 중.
- 14:11. 8·9단계. WinUI 전용 임시 창에서 D+Space 및 저장·재생, 8개 월드 시작·종료, 원본 씬 보존을 확인했다. v2 입력에 논리 영역과 안전 여백을 넣고 SceneTest::for_input에서 복원한다. Mac SDK 60개, Studio 22개, 입력 17개, CLI 46개 통과. 신규 프로젝트 tests/replay.rs와 --input-script, --expect 구현. 2D 120Hz·3D 60Hz의 36틱 점프와 지면 제거 시 오류, 잘못된 hz와 v2 문서 거부까지 game_check 통과. 실제 Studio 저장물을 CLI와 프로파일러로 옮겨 교차 검증 중.
- 14:18. 8·9단계. [재생 검사와 기존 프로젝트 연결](studio.ko.md#버그가-난-조작을-다시-실행하기). AppKit에서 실제 D+Space가 13·34틱에 눌리고 해제됨. 저장한 293바이트를 새 2D·3D 프로젝트에 재사용해 83틱, 이동 21틱, 점프 13, 착지 49·52를 확인했다. Mac 2D Metal도 같은 결과. 3D 앱은 SDK 수정 중 빌드해 이전 형식으로 한 번 실패하고 재빌드 중. WinUI 전용 창 #68 27·41틱 누름·해제 일치, 8개 월드 해제. SDK와 Studio에 한도 도달 시 Save part 복구를 추가해 검증 중.
- 14:22. 8·9단계. [실제로 저장한 입력 293바이트와 회귀 검사·Mac 측정](quality.ko.md#studio의-조작을-저장해-다른-앱에서-검사하기). Mac 및 Windows game_check 통과. Mac 2D 113.58~119.39, 3D 119.39~120.00 표시 Hz. 8개 앱에서 입력과 카운터 일치, 종료 시 winit 경고. AppKit 좁은 창 중단 84틱 Save part 복구. WinUI #69 누름·해제 27·42틱 대조. Mac SDK 62, Studio 22, CLI 47, 입력 17 통과.
- 14:33. 7·8·9단계. NavMesh::bake_floor와 이어진 문 직진 처리, 96개 배치 도달성, 폭·가중치 검사 Mac·Windows 통과. FloorNavigation 연결·프리팹 재연결 Mac 67개. FloorSurface 직접 이동·의도와 회전·문 개폐·60/120틱 등 Mac 다섯 검사와 기존 타일 일곱 검사 통과. 다음은 Studio 이름 선택·경로 미리보기와 원인 표시.
- 14:40. 7·8·9단계. Mac tile-play41와 Windows win-floor-play-125에서 SDK의 바닥 7·타일 7 통과. 이동 추적 검사는 정적 waypoint가 아닌 target의 좌표를 갱신한다. 32개 표면 조합을 문서에서 검사하고 같은 조합은 공유한다. Mac tile-play43에서 라이브러리 62+22, 편집 흐름 63 통과. Studio 이름 선택·외곽선·막힌 지점·Undo·저장·--check를 통합했다. 실제 AppKit·WinUI 창을 검증하는 중이며 다음은 복잡한 바닥 비용 측정.
- 14:49. 7·8·9단계. WinUI 70과 AppKit 154·155에서 바닥 선택, 막힘→수정→Undo/Redo→Save→Play→Pause→Step→Stop을 검증했다. Inspector 내장 실수 표기와 경고 겹침도 수정해 AppKit 156·157에서 확인, studio.ko.md에 두 창 캡처. 바닥 통로 병합으로 어긋난 벽 128개 생성 중앙값 Mac 9.55→0.384ms, Win 15.97→0.712ms. 1,024명 동일 경로 Mac 기본 틱 P95 0.151ms. 다음은 서로 다른 위치에서 같은 통로로 모일 때의 지연을 측정하고 줄이기.
- 14:59. 7·8·9단계. NavQuery::with_corridors와 try_reuse로 같은 면 사이의 A*를 공유하면서 새 좌표에 맞춘 우회·직진을 독립 탐색과 대조. Mac의 1,024개 서로 다른 시작점 대기 256틱→작은 방 4틱/긴 벽 8틱. Windows 비교·원자료 정리와 Studio 재검증 후 네트워크 품질 검사로 이어간다.
- 15:01. 7·8·9단계. Mac nav-floor19 33개, tile-play48 196개 통과. NavQuery::route로 경로 소유와 무효화 처리를 한 번에 사용할 수 있다. Windows update 131 비교와 재검증 진행. 8단계는 기존 로컬 서버에 선택적 지연·손실·일시 단절과 복구 검사를 연결한다.
- 15:09. 7·8·9단계. [바닥 성능](quality.ko.md#여러-개체가-같은-목적지로-출발할-때)의 Mac·Windows 결과와 원자료를 보존했다. 두 플랫폼 모두 마지막 출발까지 4/8틱, Windows의 128벽 틱 p95는 0.804→2.506ms. AppKit 158·159와 WinUI 71 통과. LocalServer::check_network와 --network로 Mac에서 2D·3D 서버 8개 조건의 복구와 기존 보고서 보존을 확인했다. 다음은 지연 중 상대 플레이어의 보간과 사용자 작업 흐름이다.
- 15:09. 8·9단계. AppKit 158·159 / WinUI 71·72 모두 2D·3D 경로 수정→저장→실행 통과. Mac net-lab2 24개, 30회 반복 일치. 양쪽에서 CLI 47개 및 8개 프로필 조합을 검사하는 game_check::project_server_recovers 통과. 이제 보간 지연과 끊김을 함께 실측한다.
- 15:14. 8·9단계. 상대 플레이어 보간이 두 데스크톱에서 같은 값. 120Hz 불안정 조건의 반복 표시 1,012→40틱, 표시 지연 중앙값 100→142ms. 케이스별 추가 지연을 명시한다. 다음은 프로젝트를 한 번의 명령으로 두 창에서 구동하는 기능이다.
- 15:55. 8·9단계. 코덱스 작업을 Claude가 이어받음. Mac 2D 60Hz `game run --pair --network unstable`은 두 창 접속 2/2, 종료 후 0/2 확인. **입력 유실 문제를 찾음.** recovery.rs로 30초씩 잰 기존 동작. 120Hz 불안정에서 입력 3,600개 중 1,966개만 적용, 버튼 97번 중 53번만 적용, 화면 보정 418회(최대 8틱). 60Hz 불안정 1,452/1,800, 보정 270회. 일시 단절은 60Hz 최대 15틱, 120Hz 최대 30틱 끌려감. 정상·고정 지연은 0.
  - 정한 방법. ① `InputBatch`(batch.rs)로 미확인 입력을 최대 32개 함께 보낸다. 같은 입력은 개수로 묶는다. `LocalClient`가 자동으로 보내고 직접 전송하는 앱은 `Prediction::batch()`를 쓴다. ② `ServerInputs::submit_batch`는 못 본 입력만 순서대로 받고, 큐가 차면 가장 오래된 것을 버린다. 통계는 `recovered`(반복으로 되살림)·`missed`(끝내 안 옴)·`dropped_late`(너무 늦어 버림)·`late`(따라잡기로 적용). ③ 선택 기능 `catch_up()`은 `PlayerStep::late`를 더해 한 틱에 최대 두 개를 적용한다(`PlayerStep::inputs()`). 입력이 없던 틱 수만큼만 허용해 총 적용 수가 경과 틱을 넘지 않는다. 8틱 초과 대기나 32~64틱 동안 줄지 않은 대기에만 작동하고 짧은 지터용 대기는 유지한다. ④ 템플릿은 큐 32, `catch_up()`, `Corrections` 카운터, 예측 한도에 닿으면 연결을 끊지 않고 `LocalClient::resend()`로 기다린다.
  - 남은 순서. server.rs·authority.rs·prediction.rs·local/client.rs·local/host.rs·check/stress.rs·lightyear.rs(`PacketKind::Inputs`)·lib.rs 연결 → 검사 → 템플릿 → 같은 조건 재측정 → Mac 3D 120Hz·Studio 두 창, Windows 두 창 → 문서와 결과 JSON.

- 16:32. 8·9단계. 위 설계 구현 완료. `InputBatch`·`submit_batch`·`catch_up`·`LocalClient::resend`, 템플릿 연결. [30초 측정](quality.ko.md#내-입력이-사라지지-않는지-확인하기)에서 유실·보정 0. net 테스트 Mac·Windows 전부, CLI game 50개, `project_server_recovers` 통과. Mac 3D 120Hz 두 창은 유실 패킷 328개에 미적용 0, 종료 후 0/2.
  - **고친 결함 ①.** `game run` 뒤 `studio --with-game`을 실행하고 다시 `game run`을 하면 `AppExit` 형식 불일치로 빌드가 깨졌다. `crate-type = ["rlib","cdylib"]`이면 Cargo가 기능 조합과 무관하게 같은 파일 이름을 써서 서로 덮어쓴다. 템플릿은 `rlib`만 두고 Android 패키징에서 `cargo rustc --crate-type cdylib`로 만든다. 기존 프로젝트는 `rnkit game doctor`가 알려 준다.
  - **고친 결함 ②.** Mac Studio를 `open`으로 띄우면 별도 앱으로 취급돼 데스크탑·문서 폴더의 프로젝트를 읽을 때 권한 응답을 기다리며 창 없이 멈췄다(약 2분 30초 관찰). 다시 빌드할 때마다 반복된다. 번들 안의 실행 파일을 직접 실행한다([macos_launch.rs](../../tools/rnkit-studio/src/macos_launch.rs)). 접속까지 1.5초. 출력은 파일을 거쳐 실시간으로 옮겨 터미널이 닫혀도 Studio가 살아 있다.

> 아래 16:45부터 19:19까지의 시각은 파일 수정 시각으로 다시 맞춘 근삿값이다. 처음에는 실제보다 늦은 시각이 적혀 있었다.

- 16:45. 3·6단계. 씬 조명 [Light3D](../../crates/rnkit-game-scene/src/light.rs)(점·집중·태양)와 Environment(배경·주변광·기본 태양·안개)를 씬 파일, 실행 중 변경 API, [3D 렌더러](../../crates/rnkit-game/src/scene_render/lights.rs), Studio 생성·선택·범위 표시·속성에 연결했다. 실제 Metal 화면을 읽어 색·밝기·실행 취소·안개를 검사하는 `authored_lights_and_fog_change_the_picture` 통과. Windows 두 창 3D 120Hz는 2/2→0/2, 유실 패킷 124개에 미적용 0, 표시 165Hz. Android APK는 새 `cargo rustc` 경로로 생성 확인. 다음은 4단계 조인트.

- 17:00. 4·6단계. [조인트](physics.ko.md#물체를-서로-연결하기) 여섯 종류와 [자식 충돌체](physics.ko.md#여러-도형으로-된-물체-만들기)를 씬 파일·2D/3D 풀이·코드 API·Studio(속성, 피벗·제한 표시, 대상 고르기)에 연결했다. `scene_joints` 6개, `scene_colliders` 4개가 두 차원, 60·120틱에서 통과했다. Studio workflow 66개 통과. 다음은 남은 격차 중 실행 중 레벨 전환과 트윈, 잔향, 이후 Windows 재검증.

- 17:15. 5·6·7단계. [여러 씬](studio.ko.md#여러-씬을-만들고-넘어가기). `Levels`·`LevelExit`·`rnkit game level`, 템플릿의 `open_level`. 패키지에서도 다음 씬의 그림·모델·소리를 교체한다. 이전에는 첫 씬에 없던 그림은 패키지 앱에서 영영 로드되지 않았다. 빌드 기능 선택과 소리 한도 검사가 등록된 모든 씬을 본다. 생성한 2D 프로젝트를 macOS 패키지로 만들어 입력 재생으로 문을 통과하고 두 번째 씬 전용 그림이 화면에 나오는 것을 확인했다. 2026-12-31 사용자 재확인. 목표는 게임이 아니라 엔진 패키지다. 레벨은 씬 전환 기능이며 콘텐츠를 만들지 않는다.

- 17:20. 5·6단계. [트윈](studio.ko.md#코드-없이-움직이는-물체-만들기). `Tween`·`SceneTween`, 경로와 끝 자세 표시. 하중을 싣는 승강기, 중간에 되돌리는 문, 10분 반복 후 일치를 60·120틱에서 확인. Windows에서 씬·패키지·조인트·충돌체·조명·레벨 검사와 Studio 두 창 접속 2/2 통과.

- 17:26. 5·6단계. [잔향](audio.ko.md#방과-동굴의-울림). `Reverb`·`Audio::set_reverb`, 씬의 `ReverbZone`, Studio 범위 표시. 네 가지 장치 주파수에서 요청한 감쇠 시간과 20% 이내로 일치. 256프레임 블록당 약 4µs 추가.

- 17:32. 7단계. [HUD 스크롤](gameplay.ko.md#긴-목록을-스크롤하기). 끌기·관성·휠·포커스 따라가기, 60·120틱 같은 끝 위치. 휠과 트랙패드 단위를 `Actions::scroll`에서 통일했다. 
- 17:45. 3·9단계. [거리별 표시](studio.ko.md#멀리-있는-물체를-가볍게-그리기). `DrawDistance`를 도형과 GLB 메시에 연결. Metal 화면에서 카메라를 멀리·가까이 옮겨 두 모델이 바뀌는 것을 확인. GLB도 화면에서 확인했고, 편집 중 거리 변경이 이미 보이는 물체에 반영되지 않던 결함을 고쳤다.
- 18:00. 9단계. [조명과 그림자의 비용](quality.ko.md#조명과-그림자의-비용)을 재고 그림자 예산(`SceneLighting::shadow_views`)을 넣었다. 그림자 조명 16개가 25.6→60.0(표시 상한)이다. 
- 18:10. 7단계. [한글과 프로젝트 글꼴](gameplay.ko.md#한글과-프로젝트-글꼴). HUD에서 한글이 나오지 않던 결함을 기기 글꼴 탐색으로 고치고, 에셋 ID `font`로 자체 글꼴을 쓰게 했다. 한글·가나 GPU 검사와 macOS 패키지에서 확인. `Cargo.lock`에 글꼴용 크레이트 5개 추가. 다음은 물리 디버그와 메시 콜라이더.
- 18:27. 4단계. [모델 모양 충돌체](physics.ko.md#모델-모양-그대로-부딪히기) `CollisionMesh`(Hull·Mesh·Cylinder)와 [접촉점](physics.ko.md#닿은-자리와-세기-알아내기) `contacts`·`touching`. 그릇 안에 멈추는 공(뒤집힌 배율 포함), 평평한 삼각형 경계를 튀지 않고 구르는 공, 언덕을 걷는 캐릭터, 무게와 일치하는 접촉력을 확인했다. 한글 글꼴·조명 GPU 검사가 Windows(GTX 1660)에서 통과했고 글꼴·그림자 변경 뒤 Mac 전체 회귀도 통과했다. 접촉점 API의 Windows 확인은 다음 동기화 때 한다. 다음은 2D 조명.
- 18:43. 3·6단계. [2D 빛과 그림자](studio.ko.md#2d-화면에-빛과-그림자-넣기). `Light2D`·`Ambient2D`, 저수준 `Draw2D::illuminate`, 타일 외곽선 `collision_outline`, Studio 추가·표시·선택, 템플릿 한 줄. 무작위 벽 1,440개로 그림자를 직선 검사와 대조해 벽 교차점과 빛 경계의 오류 두 가지를 고쳤다. Metal 화면에서 환경광 0.1이 계산값 68과 일치하고 상자 뒤만 어두운 것을 확인. 물리 기능을 끈 빌드가 접촉점 코드 때문에 깨지던 것도 고쳤다. 다음은 5단계 애니메이션 그래프.
- 19:06. 5·6단계. [애니메이션 상태](studio.ko.md#상황에-맞춰-애니메이션-바꾸기). `AnimatorGraph`, 값에 따른 클립 혼합, 교차 페이드, 이벤트, Studio 편집 칸과 실시간 지도. Metal 화면에서 두 클립을 반씩 섞은 위치가 정확히 중간인 것을 확인. 전에는 클립이 바뀌면 자세가 뚝 끊겼다.
- 19:06. 4단계 결함 수정. **3D 캐릭터가 평지에서 간헐적으로 멈추던 문제.** 위 검사 중에 발견했다. Rapier의 이동 분해가 평평한 바닥에서 계산 오차를 방향으로 쓰고, 넓은 면을 향한 형상 이동이 기울어진 법선을 주는 것이 원인이다. 48방향으로 3초씩 걸어 14,400틱 중 최대 3,031틱(21%)에서 속도를 10% 넘게 잃던 것이 0이 됐다. 옆으로 밀리는 오차도 12mm에서 0.06mm로 줄었다. 한 면 위에서는 [면을 따라 직접 움직인다](../../crates/rnkit-physics3d/src/queries.rs). 8·20·35도 경사도 0회다. 움직이는 발판과 두 면의 경계는 기존 경로를 쓴다.
- 19:10. 7단계. [여러 줄 글자](gameplay.ko.md#여러-줄-글자)와 정렬. 한글 문단이 상자 안에서 줄바꿈되고 왼쪽·오른쪽 정렬이 맞는 것을 Metal 화면에서 확인. 다음은 경사면과 계단 길찾기.
- 19:19. 7단계. [경사로·계단·여러 층 길찾기](studio.ko.md#경사로-계단과-여러-층을-오가기). `WalkMap`, `FloorNavigation::climb`. 머리 바로 위층의 경유점까지 경사로와 계단으로 올라갔다 내려오는 것을 60·120Hz에서, 캐릭터가 자기 발로 계단을 오르는 것과 메시 언덕의 틈 통과를 확인. 무작위 지도 40개로 연결 여부를 전수 탐색과 대조했다. 다음은 행동 트리의 시각 편집.
- 19:29. 전체 회귀. Mac 79개 묶음 646개 검사, Windows의 새 기능 검사와 GPU 검사 12개가 실패 없이 끝났다. 진행률 추정을 45~50%로 고쳤다. 다음은 행동 트리를 씬 데이터로 두고 Studio에서 편집하기.
- 19:41. 7단계. [적의 행동을 문장으로 정하기](studio.ko.md#적의-행동을-문장으로-정하기). `Brain`, 순찰에 이동을 맡기는 실행기, Studio 편집 칸과 실행 중인 줄 표시. 추적·공격·복귀, 앞줄의 가로채기, 게임 코드의 응답을 60·120Hz에서 확인. 다음은 8단계의 인터넷 접속과 저장.
- 20:17. 8단계. 인터넷 접속·로그인·저장. 새 패키지 `rnkit-game-online`(QUIC/TLS 1.3), 기기 키와 서명 입장권, 끊긴 자리 복귀, `AccountStore`, 멀티플레이 템플릿과 `rnkit game server --online`·`run --server`. Windows PC → Mac 서버 접속을 실제 네트워크에서 확인. 저장을 불러오기 전에 첫 상태를 보내던 결함과, 클라이언트를 게임 화면에 둘 수 없던 결함을 찾아 고쳤다. `Cargo.lock`에 인증서 생성용 패키지 19개 추가. 다음은 CPU와 GPU 시간축, 9단계 최적화.
- 20:47. 8·9단계. [CPU·GPU·화면을 한 시간축에](quality.ko.md#입력이-화면에-보이기까지). Metal 명령 버퍼의 실행 시각을 표시 시각과 합쳤다. 이 기록으로 입력이 화면에 45ms 뒤에 보이는 것을 찾았고, 새 프로젝트의 `Pacing::Responsive`로 프레임을 잃지 않고 37.5ms로 줄였다. 온라인 서버는 256명 동시 접속에서 끊김 0, 틱당 0.31ms. 다음은 9단계 최적화와 5단계의 부위별 애니메이션.
- 21:11. 5·6단계. [부위별 애니메이션](studio.ko.md#상황에-맞춰-애니메이션-바꾸기). `AnimatorPart`, 뼈 이름 목록(`ModelInfo::bones`), Studio 편집. 한 뼈대의 두 물체가 서로 다른 클립을 따르는 것을 화면에서 확인. 다음은 9단계 최적화.
- 21:51. 9단계. 움직이는 도형이 많은 장면을 쟀다(M1 Pro, 2,304×1,440, 그림자 켬).
  - 4,000개: 119장/초, 규칙 계산 0.34 ms. `Responsive`가 `Overlapped`보다 입력에서 화면까지 약 8 ms 빠르다(37.2 / 45.4 ms).
  - 16,000개: GPU가 한계였다. 구 하나가 멀리서도 삼각형 1,440개였다. 둥근 도형의 분할을 화면 크기에 맞춰 고르게 했다(`scene_render/detail.rs`, 12·24·48·96). 윤곽 오차는 0.5픽셀 안이다. GPU 12.7 → 5.7 ms, `Overlapped`에서 81 → 116장/초. 크게 보이는 구는 전보다 매끈하다.
  - 표시 준비 2.3 → 1.1~1.5 ms. 빠른 해시를 쓰고, 256개 넘게 움직여도 바뀐 것만 고친다.
  - 측정 도중부터 초당 장수가 60으로 묶였다. 앞서 115장이 나온 실행 파일도 60장이라 엔진 변경 탓은 아니다. macOS가 왜 그랬는지는 모른다. 그 뒤의 비교는 CPU와 GPU 시간만 썼고, 표시 준비를 줄인 뒤의 초당 장수는 재지 못했다.
  - 측정 결과에 창이 가려진 장수(`hidden_frames`, Mac)를 남기고 경고한다.
- 22:08. 5·6단계. [소리 효과](audio.ko.md#물속-무전기-대사-중-음악-줄이기). 버스마다 저음·고음 자르기, 메아리, 크기 고르기, 다른 버스가 나올 때 줄이기. `BusEffects`·`Audio::set_effects`, 씬의 `SoundZone`, Studio 범위 표시. 네 가지 장치 주파수에서 자르는 지점의 감쇠가 3dB와 일치. 사람이 귀로 들어 보지는 않았다. 다음은 손발을 목표에 맞추는 IK.
- 22:18. 5·6단계. [손과 시선 맞추기](studio.ko.md#손과-시선을-목표에-맞추기). `Reach`·`set_reach_weight`, 애니메이션 뒤에 뼈 두 개를 굽히거나 머리를 돌린다. 임의의 팔과 목표 1,000쌍에서 길이와 도달을 확인하고, 화면에서 손의 픽셀 위치를 확인. 실제 캐릭터 파일로는 아직 보지 않았다. 남은 것은 바닥에 발 붙이기.
- 22:46. 5단계. [발을 바닥에 붙이기](studio.ko.md#손과-시선을-목표에-맞추기). `ReachKind::Foot`, `ScenePlayer::surface_below`. 30cm 높거나 낮은 바닥에서 화면의 발이 위아래로 같은 만큼(25픽셀) 움직인다. 실제 걷는 캐릭터로는 아직 보지 않았다.
- 23:15. 9단계. [처음 실행하는 시간](quality.ko.md#처음-실행하는-시간). Bevy가 macOS에서만 셰이더를 렌더 스레드에서 하나씩 만들고 있었다. 전용 스레드로 나눠 약 9초 → 3초, 로딩 화면은 약 9초 → 1초. 게임 도중 새 재질이 나올 때의 멈춤은 333 ms → 17~33 ms. `vendor/game/bevy_render`를 추가하고 새 프로젝트에 등록했다. 화면 속도는 이 측정부터 다시 119장/초로 돌아왔다.
- 01-01 00:06. 7단계(이동과 길 찾기). 사다리와 점프. `NavigationLink`, `WalkMap::set_links`, `open_link`, Studio 연결선. 30·60·120Hz에서 오르내리기와 도착을 확인.
  - 만들다 찾은 예전 결함 둘을 고쳤다. 고르지 않은 바닥의 길이 막는 것 없이 꺾이던 것, 목적지가 격자 경계에 놓이면 0.17 mm 앞에서 영원히 도착하지 못하던 것.
  - 추적과 공격이 층의 높이를 구분한다. 쫓아갔던 경비가 자기 층으로 돌아간다.
  - 16,000개 장면의 표시 준비를 줄인 뒤의 초당 장수는 이번에도 재지 못했다. Mac 화면이 다시 60장으로 묶였다. 상자 하나짜리 장면도 같고, 같은 시각 다른 프로그램의 화면 콜백은 120이었다. 창에서 120Hz를 직접 요청해 봤지만 바뀌지 않아 그 코드는 넣지 않았다.
- 01-01 00:23. 7단계. 캐릭터의 사다리 동작. 3D 걷기, 2D 플랫폼, 순찰하는 캐릭터가 같은 `NavigationLink`를 탄다. 30·60·120Hz에서 오르내리기, 매달리기, 놓기, 뛰어서 잡기를 확인.
- 01-01 00:46. 9단계. Windows에서 셰이더 준비를 쟀다. 45개에 0.30초이고 전용 스레드는 차이가 없다. 원격 세션에서는 창이 그려지지 않아 창 없는 검사(`startup_gpu.rs`)를 만들었다.
- 01-01 01:15. 3·9단계. [가져온 모델의 자동 단순화](quality.ko.md#입력이-화면에-보이기까지). `lighter_meshes`, `ModelDetail`. 바위 500개(1,000만 삼각형)에서 63 → 119장/초, 10,000개(2억 삼각형)에서 8 → 60장/초. 공 모양에서 기록한 오차와 실제 깊이가 일치. 그림자에는 더 단순한 대역을 쓴다. 실제 캐릭터 파일과 휴대폰에서는 아직 보지 않았다. 단계를 에셋 빌드 때 미리 만드는 것이 남았다.
- 01-01 02:37. 5·6단계 확인.
  - 실제 뼈대가 있는 여우 모델(Khronos의 Fox, 저장소에는 넣지 않음)로 부위별 동작, 시선, 발 붙이기를 화면에서 확인했다. 걸으면서 목만 둘러보고, 공을 바라보고, 한 발만 계단 위에 놓는다. 앞의 "실제 캐릭터로는 보지 않았다"는 이 셋에 대해 해소됐다. 이 모델에는 삼각형 목록이 없어 자동 단순화는 적용되지 않는다. 뼈대가 있는 모델의 단순화는 여전히 미확인이다.
  - Studio 편집·재생·되돌리기를 1,500회(약 20분, 창 없는 화면) 반복했다(`a_long_session_leaves_nothing_behind`). 남은 개체 320, 메시 12, 재질 2로 처음과 같고 느려지지 않았다. 상주 메모리는 240MB에서 135MB로 내려갔는데, 시스템이 메모리를 압축한 값이라 누수가 없다는 근거로는 쓰지 않는다. 실제 창과 복수 화면에서의 장시간 사용은 확인하지 않았다.
- 01-01 03:00. 3·9단계. 모델의 단순한 단계를 에셋 빌드 때 만든다(`embed_lighter`, GLB의 `RNKL` 구획). 켤 때 계산하지 않는다. 뼈대가 있는 모델(센티미터 단위, 관절 4개)에서 휘는 중에도 표면이 닫혀 있고 윤곽이 같은 것을 확인했다. 점 목록만 있는 메시도 처리한다.
- 01-01 03:40. 4·9단계. 물체가 많은 넓은 땅. 큰 바닥 하나에 물체가 많이 닿으면 첫 틱이 멈추던 것을 고쳤다(12,000개 740 → 37 ms, 4,000개 77 → 11 ms). 바닥을 나중에 등록한다. 잠든 물체는 건너뛴다(12,000개 2.1 → 0.8 ms/틱). 플레이어 주변만 계산하는 기능은 재 보니 필요하지 않아 만들지 않는다.
- 01-01 04:52. 3·9단계. [하늘과 화면 효과](studio.ko.md#하늘과-화면-효과). `Picture`, `Environment::sky`, `SceneQuality`, `set_picture`. 새 3D 프로젝트의 기본이다. 설정 18가지와 품질 단계를 한 게임 안에서 차례로 바꿔 화면과 HUD를 확인한다(`picture_gpu.rs`).
  - Bevy 0.20은 자동 노출을 꺼도 마지막 밝기를 계속 적용한다. 끌 때 0만큼 조절하는 설정으로 바꿔 약 1초에 걸쳐 돌아오게 했다.
  - 필요할 때만 그리는 화면에서 하늘빛과 계단 제거가 끝날 때까지 그린다. 가만히 있는 Studio의 CPU는 0%다.
- 01-01 04:52. 4단계. 쉬고 있는 물체의 모양이나 크기를 바꾸면 바닥에 묻히던 예전 결함을 고쳤다.
- 01-01 05:41. 3·7단계. [도형 재질](studio.ko.md#도형에-재질-붙이기) `Surface3D`. 색, 요철, 거칠기·금속, 발광, 투명, 잘라내기. Studio의 Assign이 같은 재질의 이미지를 함께 붙인다.
  - 무늬 크기는 셰이더가 아니라 도형의 좌표로 맞춘다. 모든 기기와 그림자에서 같은 결과가 나온다. 크기와 이미지가 같은 도형은 모양과 재질을 함께 쓴다.
  - 공의 극점에서 요철 방향이 0이 되어 화면 전체가 검게 나왔다. 잘못된 색 하나가 빛 번짐과 계단 제거를 거쳐 퍼진 것이다. 도형과 불러온 3D 모델 모두에서 그 값을 고친다.
  - Mac 60묶음 499개 통과.
- 01-01 06:37. 3·9단계. [빛줄기](studio.ko.md#하늘과-화면-효과) `Environment::haze`와 [자동 해상도](studio.ko.md#프레임이-떨어질-때-해상도를-자동으로-낮추기) `SceneResolution`.
  - 3D를 적은 픽셀로 그리고 여러 장을 모아 원래 해상도로 되살린다. 1,600×900 장면에서 원본과의 차이는 67% 크기에서 41.4dB, 50%에서 38.2dB다. 단순 확대는 36.4dB와 34.4dB다. 전환 첫 프레임에 빈 화면이 없는지도 검사한다(`resolution_gpu.rs`).
  - 자동 조절은 모의 실험으로 확인한다. 주사율에 맞춰 프레임이 나오므로 한 단계 낮춘 결과만으로 효과를 판단하면 틀린다. 가장 낮은 단계까지 가 보고 판단한다.
  - GTX 1660 SUPER, 1,600×900, 물체 700개, 하늘과 모든 기본 효과에서 GPU 합계는 약 3ms다. 가장 큰 단계도 0.63ms다.
  - Mac의 그래픽 시간은 이날 비교할 수 없다. 시뮬레이터의 다른 앱이 그래픽 장치를 계속 쓰고 있었다.
- 01-01 06:46. 3·5·9단계. 이미지 압축과 축소판. 외부 라이브러리 없이 BC7, BC5, ASTC 압축기를 만들었다(`blocks.rs`). 시험 그림에서 원본과의 차이는 BC7 50.1dB, BC5 51.1dB, ASTC 49.1dB다. M1 Pro가 세 형식을 읽은 값이 엔진의 계산과 맞는다(`blocks_gpu.rs`).
  - 지금까지 3D 모델 안의 이미지에는 축소판이 없었다. 멀리 있는 모델이 깜박이고 메모리도 4배로 썼다. 이제 개발 중에도 축소판을 만든다(`pictures.rs`).
- 01-01 07:24. 3·4·6·7단계. [지형](studio.ko.md#언덕과-골짜기-만들기) `Terrain`. 붓으로 올리고 파고 칠하기, 네 가지 땅, 거리별 단순화, 충돌, 길찾기, 플레이 중 변형(`terrain.rs`, `scene_render/terrain.rs`).
  - 충돌은 물리 엔진의 높이맵이다. 화면과 같은 대각선으로 칸을 나눈다. 한쪽 축만 뒤집은 지형에서 대각선이 달라지던 것을 검사에서 찾아 고쳤다.
  - 획 하나가 끝날 때까지는 미리보기 월드만 바뀐다. 바뀐 32칸 조각만 다시 만든다.
- 01-01 07:46. 3·6단계. [데칼](studio.ko.md#바닥과-벽에-그림-붙이기) `Decal3D`. 화면의 깊이로 상자 안의 표면을 찾아 비춘다. Bevy의 데칼은 축소판을 쓰지 않고 색과 투명도 조절이 없어 직접 만들었다(`scene_render/decals.rs`).
- 01-01 08:01. 3·4·6단계. [물](studio.ko.md#호수와-바다) `Water3D`. 깊이에 따른 색과 굴절, 물가의 거품, 하늘 반사, 부력과 물살(`scene_render/water.rs`, `body/float.rs`). 60Hz와 120Hz에서 뗏목이 같은 높이에 뜬다.
- 01-01 08:37. 3·6·7단계. [풀밭과 숲](studio.ko.md#풀밭과-숲) `Scatter3D`. 지형에 칠한 땅을 따라 풀이나 모델이 저절로 자란다. 구역마다 메시 하나로 묶고, 한 화면에 조금씩 만든다(`scene_render/scatter.rs`).
  - **앞선 기록을 고친다.** 04:52에 기록한 `Picture`의 Contact shadows는 실제로 동작하지 않았다. Bevy는 조명마다 따로 켜야 한다. 조명에서 켰다. 화면 설정 검사가 "그려진다"만 확인하고 "달라진다"를 확인하지 않아서 놓쳤다. 이제 모든 설정이 화면을 바꾸는지 검사하고, 움직임 흐림은 도는 물체로 확인한다.
- 01-01 08:57. 3·9단계. 물에 비치는 물체와 물속의 굴절. 완성된 화면의 복사본에서 색을 가져오고, 깊이를 따라가며 반사된 물체를 찾는다. 물 표면에 그림자가 이중으로 보이던 것도 고쳤다. 풀밭까지의 변경은 Mac 70묶음 641개, Windows 59묶음 476개를 통과했다.
- 01-01 09:02. 4·5단계. 3D 캐릭터의 걷기와 헤엄치기(`spatial_motion.rs`). 60Hz와 120Hz에서 같은 높이에 뜨고 1초 동안 5mm 넘게 흔들리지 않는다. 애니메이션 값 `swimming`을 더했다.
- 01-01 09:19. 9단계. [풍경의 그래픽 시간](quality.ko.md#풍경을-이루는-기능의-그래픽-시간)을 패스별로 쟀다. 지형, 풀, 물, 데칼, 하늘을 모두 켜고 GTX 1660 SUPER, 1,600×900에서 7.4ms다. 풀과 흩뿌린 모델은 물 아래에 나지 않는다.
- 01-01 09:36. 6·9단계. `rnkit game init 이름 --player --landscape --dimension 3d`. 언덕, 길, 풀밭, 호수, 플레이어가 있는 새 프로젝트. 씬 파일은 `player-land.scene`이고, 만드는 코드와 어긋나면 검사가 실패한다.
- 01-01 09:42. 3·9단계. 도형 재질의 반사 `Surface3D::reflections`(`scene_render/mirror.rs`). 켜고 끈 화면을 비교해 벽이 바닥에 비치는지 검사한다. Windows에서 실패하던 `rnkit` 설정 검사는 작업본에 `examples/counter` 폴더가 없어서였다. 폴더를 넣으니 통과한다.
- 01-01 10:14. 4·9단계. [지형과 물 위의 물체가 드는 시간](quality.ko.md#지형과-물-위의-물체가-드는-시간). 언덕에서 구르는 공 1,000개가 한 틱에 2.5ms다.
- 01-01 10:15. 2·3단계. 지형, 풀, 물, 데칼, 비치는 재질이 있는 레벨 40개를 오간 뒤 개체·메시·이미지·기본 재질 수가 처음과 같다(`terrain_gpu.rs`). 이 세는 대상에 지형·풀·물·데칼·반사의 전용 재질은 들어 있지 않다. 반사까지의 변경은 Mac 69묶음 628개, Windows 59묶음 480개를 통과했다.
- 01-01 10:18. 6단계. Studio 1,500회 반복 편집이 21분 동안 통과했다. 개체 362, 메시 12, 재질 2로 일정하다. 이 반복에는 도형과 모델만 있었다. 지형, 풀, 물, 데칼을 매 회 만들고 재생하고 지우도록 검사를 넓혔고 60회를 통과했다. 이때 메모리가 308MB에서 311MB로 늘어 500회로 다시 확인했다(아래).
- 01-01 10:36. 6단계. 지형, 풀, 물, 데칼을 포함한 Studio 반복 편집 500회가 18분 동안 통과했다. 개체 362, 메시 14, 재질 2로 일정하다. 메모리는 84회째 304MB, 416회째 308MB, 500회째 295MB로 오르내리며 계속 늘지 않는다. 창 없이 그린 결과다. 실제 창과 여러 화면에서는 확인하지 않았다.
- 01-01 11:07. 6·9단계. Windows Studio 검사가 메모리를 약 840MB로 보인 이유는 두 가지다. 검사가 Windows에서만 예약한 메모리를 쟀고, 렌더러가 그래픽 메모리를 큰 단위로 잡았다. 이제 두 시스템 모두 실제로 올라온 메모리를 재고, 작은 단위로 잡는다. 845MB가 587MB로 줄었고 풍경 장면의 속도는 같다. [측정값](quality.ko.md#windows에서-잡아-두는-메모리)
- 01-01 11:47. 9단계. [한 프레임이 화면에 나오기까지](quality.ko.md#입력이-화면에-보이기까지)를 Windows에서도 기록한다. DirectX 12와 Vulkan의 GPU 시각을 CPU와 같은 시계로 얻는다. 검사는 `times_gpu.rs`와 `terrain_gpu.rs`의 `a_recording_places_every_frame_on_one_clock`이다. Windows의 화면 표시 시각과 실제 게임 창은 남았다. SSH 세션에서는 창이 화면을 갱신하지 못해 `rnkit game profile`이 시간 초과로 끝난다. 기록을 꺼도 같다.
- 01-01 13:21. 3·6단계. **정정.** 01-01의 풍경 그래픽 시간과 Studio 메모리는 DX12가 아니라 Vulkan에서 잰 값이다. Windows에서 `WGPU_BACKEND`를 정하지 않으면 Vulkan이 선택된다. Windows Studio는 DX12를 쓰므로 이제 그래픽 검사를 두 방식으로 모두 돌린다.
- 01-01 13:21. 3단계. DirectX에서 풀이 엉뚱한 자리에 그려지던 오류를 고쳤다. `instance_index`를 변수에 담으면 번역 과정에서 시작 번호가 빠진다([naga 2416](https://github.com/gfx-rs/naga/issues/2416)). 그래픽 검사는 만들지 못한 셰이더가 있으면 실패한다. 수정 후 DirectX에서 통과했다.
- 01-01 13:41. 3·6단계. [DirectX의 셰이더 번역기](quality.ko.md#directx의-셰이더-번역기)를 새것으로 바꿨다. 지형 조명 패스가 6.0ms에서 1.4ms가 됐다. 기본 번역기로는 30초 안에 나오지 않던 모션 블러도 나온다. 창 없는 그래픽 검사에서 확인했다.
- 01-01 14:17. 전체 회귀. Mac 80묶음 728개, Windows 66묶음 494개 통과. Windows의 그래픽 검사는 DirectX와 Vulkan에서 각각 돌렸다.
- 01-01 16:20. 3·9단계. [한 장을 준비하는 CPU 시간](quality.ko.md#한-장을-준비하는-cpu-시간)을 재고 줄였다. DirectX에서 물체 3,000개가 68ms에서 6.9ms로, 나머지 장면은 약 13~31% 줄었다. 하늘 표도 0.45ms에서 0.22ms로 줄였다.
- 01-01 16:20. 6단계. Mac에서 지형 프로젝트를 연 실제 Studio 창을 60분 켜 두었다. 끝까지 살아 있었고 가만히 둘 때 CPU를 거의 쓰지 않았다. 끝날 때 메모리는 521MB, 최고 771MB였다. 조작 없이 둔 결과다. 중간 메모리는 OS가 내보낸 만큼 빠진 값(`rss`)으로만 적어 늘었는지 판단할 수 없다.
- 01-01 17:02. 6단계. 실제 Studio 창의 메모리를 1분마다 40번 적었다. 처음 33분은 557MB로 같았다. 이후 창이 다시 그려질 때 746MB까지 올랐고 마지막 값은 560MB다. 조작을 계속한 결과는 아니다.
- 01-01 17:02. 3단계. 지형이나 호수가 끝나는 곳과 하늘 사이의 회색 띠를 먼 안개 색으로 맞췄다. 하늘이 비추는 빛도 조금 푸르러진다. Mac과 Windows의 두 방식에서 화면 검사를 통과했다.
- 01-01 17:02. 전체 회귀(하늘색을 바꾸기 전). Mac 74묶음 673개, Windows 68묶음 496개 통과.
- 01-01 18:39. 2·9단계. **처음으로 실제 아이폰에서 확인했다.** 독립 게임이 iOS 27에서 시작하자마자 종료됐다. 씬 생명주기를 선언하지 않았기 때문이다. 선언한 뒤에도 winit의 창이 화면에 없는 씬에 붙어 검은 화면이었다. 연결된 씬으로 옮겨 해결했다(`rnkit-game-apple/src/scene.rs`). 앱 안의 `game_view`는 영향이 없다. [측정값](quality.ko.md#아이폰-17에서-잰-값)
- 01-01 18:39. 2단계. 독립 게임이 iOS에 주사율을 요청한다. `DisplayRate`의 기본은 60이고 120을 고를 수 있다. 뜨거우면 60으로 내린다.
- 01-01 18:39. 1·9단계. DirectX 번역 결과를 남겨 [다시 여는 시간](quality.ko.md#다시-여는-게임-화면)을 줄였다. 게임 네 개를 여닫는 검사 `views_gpu.rs`를 추가했다.
- 01-01 18:39. 8단계. 두 컴퓨터로 나눈 256명 접속을 쟀다. 맥미니의 검사 폴더는 `~/rnkit-check`이고 남아서 도는 프로세스는 없다.
- 01-01 19:39. 2·3·9단계. 아이폰 17에서 [점프하며 걸을 때의 끊김](quality.ko.md#아이폰-17에서-잰-값)을 고쳤다. 점프나 풀 만들기가 아니라 GPU를 한계 가까이 쓴 것이 원인이었다. 자동 해상도가 GPU 시간을 읽는다. 메시 메모리를 작게 나누는 시도는 효과가 없어 되돌렸다. 기본 60장의 고르지 않은 간격은 남았다.
- 01-01 20:07. 2단계. 아이폰의 기본 60장을 고르게 하려는 [세 가지 시도](quality.ko.md#아이폰-17에서-잰-값)가 효과가 없어 되돌렸다.
- 01-01 20:21. 2단계. 아이폰의 [고르지 않던 간격](quality.ko.md#아이폰-17에서-잰-값)을 해결했다. 화면 버퍼를 그리기 뒤에 받는다. 기본 60장에서 늦은 장이 61~92장에서 0장이 됐다. 프레임 시작은 화면 갱신 신호에 맞춘다.
- 01-01 20:21. Windows 67묶음 495개 통과(iOS 변경 전까지).
- 01-01 21:28. 1·2·5단계. 앱 안의 `game_view`를 [아이폰 17에서 확인](quality.ko.md#아이폰-17에서-잰-값)했다. 여닫기 55번, 떠났다 돌아오기 5번을 통과했다. 크기가 0이면 이유를 출력한다. 뜨거운 폰에서는 60장으로 쉰다. 소리와 전화는 확인하지 않았다.
- 01-01 21:28. 9단계. 게임 코드의 [누수와 복사](quality.ko.md#새로-잡는-메모리)를 살폈다. 장마다 쌓이는 메모리는 없었고 두 곳의 복사를 없앴다. 힙을 세는 `tools/rnkit-heap-count`를 추가했다.
- 01-01 21:44. 7단계. 게임 화면의 [끌어다 놓기](gameplay.ko.md#끌어다-놓기). `Widget::carry`·`accept`, `WidgetTree::dropped`·`put`·`inside`. 실제 화면과 터치로는 아직 확인하지 않았다. 다음은 위젯에 그림 넣기, 진동, 화면 전환 효과다.
- 01-01 22:19. 7단계. 위젯에 그림 넣기: HUD 위젯에 2D 그림을 **Assign**하면 비율을 지켜 안에 그린다(3D 씬 위에서도, 네 색 픽셀 확인). 새 3D 프로젝트도 그림을 읽는다. 진동: `ctx.feel(Feel::Heavy)`와 위젯의 **Vibration**. 게임패드: 문서와 달리 실제 패드가 연결돼 있지 않았다. Mac·Windows에 `bevy_gilrs`를 넣었다. 실제 패드로는 확인하지 못했다. Mac 58개 묶음 391개 통과. 할 일: Mac 패드 진동과 iPhone 패드(GameController), Android 진동, iPhone에서 진동 확인.
- 01-01 22:19. **미해결 · iPhone 강제 재시작.** 01-01 22:15에 iPhone 17이 `userspace watchdog timeout: runningboardd`로 재시작됐다. 그 전부터 `App`(pid 70997, 엔진의 작업 이름이 있어 검사 앱 `inapp`으로 추정, 메모리 1.5GB)이 시작 약 84초 뒤부터 GPU를 기다리며 굳어 있었고 `com.Metal.CommandQueueDispatch`가 커널에서 깨어나지 않았다. 원인은 모른다. 볼 곳: `setAllowsNextDrawableTimeout(false)`(vendored `metal/surface.rs`), 화면 밖에서의 제출, 메모리 증가. 해결 전에는 iPhone에서 검사를 돌리지 않는다.
- 01-01 22:24. 7단계. 씬 사이의 전환 효과(`Curtain`, 출구의 **Change**)와 캡션 일부의 색(`[#rrggbb]…[/]`). `Draw2D::cover`로 글자 위에도 그린다. 새 GPU 검사 `curtain_gpu`가 글자까지 덮이는지와 색을 픽셀로 본다. 작업 순서 2번의 기능은 모두 들어갔고 iPhone 확인만 남았다. 다음은 3번 대화·아이템·퀘스트·번역이다.
- 01-01 22:35. 7단계. 작업 순서 3번 시작. 새 패키지 [`rnkit-game-story`](../../crates/rnkit-game-story/src/lib.rs). 글 파일 하나에 `item`·`quest`·`talk`를 적는다. `Story`(글), `Progress`(숫자·가방·퀘스트, 저장 파일에 넣음), `Talk`(진행 중인 대화, 저장 가능), `Texts`(번역, 적은 문장이 열쇠, `{gold}` 자리에 숫자). 틀린 곳은 줄 번호로 알려 준다. 엔진에서는 `rnkit_game::story`. 남은 것: 에셋 종류로 등록해 빌드에 넣기, 대화 창과 가방 화면 연결, Studio 편집, 사용법 문서. Windows 전체 검사(전환 효과와 이야기 이전 코드) 68묶음 500개 통과.
- 01-01 23:00. 7단계. 이야기를 게임에 연결. 에셋 종류 `story`·`texts`, `Book`(프로젝트·패키지에서 읽기, 언어), `TalkBox`(대화 창, 글자가 하나씩 나옴), 부품 **Talker**, `ScenePlayer::hold_character`, Studio의 **Add dialogue panel**. 새 프로젝트는 코드 없이 대화가 된다. [사용법](gameplay.ko.md#대화-아이템-퀘스트). 걸어가 말 걸기·고르기·보상·키보드 조작·좁은 화면을 검사한다. 이름 칸이 좁은 화면에서 숨던 문제를 그림으로 찾아 고쳤다. 다음은 가방 화면과 아이템 그림, Studio의 이야기 편집.
- 01-02 00:09. **진행 방식 변경(사용자 결정).** 기능을 전체적으로 먼저 다 만들고 그다음 하나씩 다듬는다. 만드는 동안에는 기능마다 짧게만 확인하고, Mac·Windows 전체 검사는 큰 묶음이 끝날 때 한 번 한다. 진행을 막지 않는 버그는 아래 목록에 적고 넘어간다.
- 01-02 00:09. 앱 안의 게임 화면이 덜 그려진 채(회색·남색·누런 땅·검정) 보이던 것을 고쳤다. `cover_until_ready`가 첫 완성 그림까지 내보내지 않고 게임 시간도 그때 시작한다. 하늘빛도 기다린다. Windows·Android 화면에서는 확인 전이다.
- 01-02 00:20. 3·4번의 기능과 5번 일부. 가방 화면(`BagView`, **Add bag panel**), 아이템 그림(`set_icon`), 맵 자동 생성(`rnkit-game-generate`), 꺼 둔 시간(`Away`), 1인칭과 시점 돌리기(`Character::view`·`look_speed`), 컷신(**Cutscene**, `play_cutscene`). 각각 작은 검사만 통과했다. 창에서 마우스를 숨기는 것과 그림은 눈으로 보지 않았다. 다음은 2D 뼈대 애니메이션, 출시 연결, 장르 확장이다.
- 01-02 00:30. 5번의 2D 뼈대 애니메이션(**Puppet**), 8번의 유닛 선택·대형·서로 피하기(`ai::crowd`), 음악 박자(`audio::{Beat, SongClock, Lane}`), 자동차(**Vehicle**), 6번 일부인 기기 안 업적과 점수판. 각각 작은 검사만 통과했고 눈으로 보거나 손으로 몰아 보지 않았다. 다음은 6번의 출시 준비와 7번 Studio 편집 화면이다.
- 01-02 00:52. 6·7번. Studio에 이야기·컷신·뼈대 동작을 적는 칸(실제 창에서 이야기 칸 확인). 구매를 한 번만 주는 `Progress::deliver`. iOS 빌드에 아이콘·버전·방향·개인정보 파일·`.ipa`. 서명하지 않은 iOS 앱을 만들어 안의 값을 확인했다. 서명한 `.ipa`와 스토어 업로드는 해 보지 않았다.
- 01-02 01:19. **열 때 색이 틀리던 문제를 고쳤다.** 재질 표를 카드에서 되읽어 보니 도착한 뒤에 물체 자료(`MeshUniform`)로 덮여 있었다. Bevy 0.20.1의 `allocate_uniforms`는 셰이더가 준비되지 않으면 조용히 건너뛰는데, `mesh_preprocess`는 그것을 기다리지 않는다. 그러면 `early_instance_count`가 0으로 돌아가지 않고 쌓여 자리 밖에 쓴다. vendored `pipeline_cache.rs`에서 앞 작업이 준비될 때까지 `mesh preprocessing`을 내주지 않는다. 작은 씬을 여는 270번 중 틀린 색 0번(고치기 전 190번 중 6번), 첫 화면이 검던 것도 0번(고치기 전 약 40%). 검사는 `views_gpu::white_stays_white`. iPhone 강제 재시작도 이 잘못된 쓰기 때문일 수 있으나 기기에서 확인하지 않았다.
- 01-02 01:19. 맵 생성 버튼(**New map**), 컷신 시간 줄(막대를 끌어 시각을 바꿈), Android 아이콘.
- 01-02 01:28. 게임 화면을 닫을 때 멈춘 GPU를 5초까지만 기다린다(`wait_for_idle`). Windows 메모리 검사의 실패는 도구의 착각이었다. 2,000장을 더 그려도 한 장에 40바이트만 남는다. 판정을 실제로 남은 양으로 바꿨다.
- 01-02 02:11. **iPhone 17에서 확인.** 고친 엔진으로 앱 안의 게임을 12번씩 두 차례 열고 닫았다. 멈추지 않았고 메모리는 581→526MB, 속도는 대부분 초당 112~120장이다. 두 번째에는 화면 색을 직접 재서 12번 모두 같았고 열린 직후와 나중도 1/255 안에서 같았다. 강제 재시작이 사라졌는지는 더 오래 써 봐야 안다. 진동·소리·끌기·대화는 시험판을 올려 두고 사용자 확인을 기다린다.
- 01-02 02:11. 소리 있는 게임을 RNKit 앱에 넣으면 iOS 링크가 실패하던 것을 고쳤다(`rnkit-game-audio`가 AudioToolbox·AVFAudio를 적는다). `set_visible`이 움직이지 않는 개체와 그 자식에 듣지 않던 것을 고쳤다. 1인칭에서는 캐릭터 자신의 모양을 그리지 않고 자식(손, 무기)은 그린다. Studio 빈 씬의 안내 글자 위치를 고쳤다. Mac에서 완성된 첫 화면까지 작은 씬 0.4초, 풍경 씬 0.9초(최적화 빌드).
- 01-02 02:24. 메모리를 줄였다. 휴대폰 설정·1,110×1,380에서 그래픽 메모리 311→194MB(Mac 측정), iPhone 17의 앱 전체는 자리 잡은 뒤 약 545→460MB다. ① 풀 모양 자료를 Bevy의 압축으로 절반 아래로(91→40MB). **위치 압축을 켜면 풀이 사라진다.** 그림을 비교하다 찾아 위치만 뺐고 원인은 모른다. ② 씬에 놓은 Sun이 품질과 상관없이 그림자 지도 네 장을 쓰던 것을 설정대로(휴대폰 2장). ③ 그림자를 내는 전등이 없으면 전등 그림자 지도를 16픽셀로. iPhone에서 12번 열어 색이 그대로임을 확인했다.
- 01-02 02:43. 자동차와 유닛 시험판을 iPhone 17에서 저절로 움직이게 해 쟀다(1,110×1,860, 각 1분 안쪽). 둘 다 처음 몇 초 뒤로는 거의 초당 120장, 앱 전체 메모리는 자동차 약 390MB, 유닛 90명 약 252MB. 유닛은 기록한 순간마다 서로 24.8포인트 이상 떨어져 있었다. 자동차는 빠를 때 핸들을 꺾으면 옆으로 크게 미끄러져 속도를 잃었다. 바퀴가 가리키는 만큼만 돌게 하는 자세 안정을 넣었다: 둥근 길을 도는 시험에서 평균 13.5→23.9m/s, 가장 큰 미끄러짐 118→8도. 손 브레이크를 당기면 전처럼 미끄러진다. `tests/vehicle.rs`에 검사를 더했다. 사람이 손으로 몰아 본 느낌은 아직 모른다.
- 01-02 03:14. 2·6단계. 빠져 있던 기능을 채웠다.
  - 휴대폰의 게임 컨트롤러(`rnkit-game-host/src/pads.rs`). iPhone은 GameController와 CoreHaptics, Android는 게임 화면의 키·움직임 이벤트. 연결·입력·분리 검사 통과, 두 휴대폰용 앱 빌드 성공. **실제 컨트롤러로는 아직 눌러 보지 않았다.**
  - Android 진동. 허락을 받을 필요가 없는 화면 진동을 쓴다. 실기기 확인 전.
  - 새 패키지 `rnkit-scores`: 로그인, 점수 보내기, 상위 점수, 업적, 시스템 화면 열기. Mac·iOS·Android용 빌드 성공. 개발자 계정에 게임을 등록해야 해서 실제 서비스로는 확인하지 않았다.
  - 소리가 든 게임을 넣은 앱이 Android로 빌드되지 않던 것을 고쳤다(`rnkit-game-audio`의 확장 선언에 `optional`).
  - 자동차와 유닛은 여기서 멈춘다. 조작감은 게임을 만드는 사람이 정한다.
- 01-02 03:35. 6단계. 게임 하나로 된 앱에서도 결제와 순위표를 부른다. `Later<T>`(기다리는 일), `rnkit_store::updates()`. Mac 게임은 시스템의 Swift 라이브러리 위치가 적혀 있지 않아 켜자마자 죽었고, 게임 틀의 `build.rs`에 넣어 고쳤다. 만든 Mac 앱을 켜서 두 서비스의 대답을 받았다(등록하지 않은 앱이라 로그인 거절, 상품 0개). iPhone용은 빌드까지 확인했다. 앞 코드의 Windows 전체 검사는 87묶음 모두 통과.
- 01-02 04:05. 2·9단계. Android의 게임 하나로 된 앱을 RNKit 앱으로 포장한다(`rnkit-game-build/src/package/android/app.rs`). Android 16 가상 기기에서 켜서 확인한 것: 가로 전체 화면, 컨트롤러 버튼(넣어 준 입력) 3번 중 3번, 홈으로 나갔다 돌아온 뒤 화면과 입력, 결제와 순위표가 대답함(계정이 없어 로그인 안 됨·연결 안 됨). 시험용 열쇠로 서명한 `.aab`도 만들었다. 실제 Android 기기와 진동은 확인하지 않았다.
  - **Android의 게임 화면이 하얗게 멈추던 것을 고쳤다.** 첫 화면을 가리려고 그림을 버렸는데, Vulkan은 버린 그림을 돌려주지 않아 몇 장 뒤에 멈췄다. Android에서는 보여 주지 않을 뿐 계속 내보낸다(`cover.rs`, `surface.rs`).
  - 아주 짧게 누른 버튼을 놓치던 것을 고쳤다.
- 01-02 04:22. 8단계. 접속 서버를 공격하는 쪽에서 읽고 빠진 세 가지를 막았다(`rnkit-game-online/src/limits.rs`): 로그인 자리를 혼자 다 차지하기, 신호를 끝없이 보내기, 가짜 기기로 자리 채우기. 진짜 암호화 연결로 공격하는 검사 세 개(`attacks.rs`)와 기존 검사 통과. 내가 직접 읽은 것이며 전문가 검토는 아니다.
- 01-02 04:22. 6단계. Mac에서 게임 화면이 처음 열린 모니터의 주사율에 묶이던 것을 고쳤다(`display.rs`). 지금 있는 모니터를 1초마다 다시 본다. 모니터가 하나뿐이라 옮겨 보는 확인은 하지 못했다.
- 01-02 04:41. 6단계. Studio에서 만들기·복제·되돌리기·재생·지형·물·풀·삭제를 500번 되풀이했다(1357s, Mac, 창 없는 화면). macOS가 세는 메모리로 378MB(84번째) → 364MB(끝)이고 남은 개체·메시·재질 수도 같다. 예전에 쓰던 `rss`는 압축된 부분이 빠져 결론을 못 냈었다. 새 멀티플레이 프로젝트의 서버 틀은 한 집에서 8자리까지만 받는다.
- 01-02 04:54. 9단계. **사용자 결정: Unity와 비교해 최적화와 그래픽을 올린다. Android 실기기와 광고는 나중. 게임 패키지는 완벽해졌을 때만 crates.io에 올린다.** Unity 6000.7.1f1을 설치했다. 로그인과 라이선스는 사용자만 할 수 있어 아직 재지 않았다. 양쪽이 같은 파일을 읽는 장면 네 개와 측정(`tests/duel_gpu.rs`, 작업물은 `target/claude/duel`)을 만들었다. M1 Pro, 1920×1080, High에서 우리 쪽 첫 값(중간값):

  | 장면 | CPU | 그래픽 |
  |---|---|---|
  | 물체 10,000개 | 6.4ms | 14.4ms |
  | 떨어지는 상자 3,000개 | 15.7ms | 10.5ms |
  | 전등 64개 | 3.8ms | 10.5ms |
  | 물체 100개, 재질 보기 | 4.3ms | 12.4ms |

  물체가 100개뿐인 장면에도 CPU 4ms와 그래픽 12ms가 든다. 여기부터 줄인다.
- 01-02 05:47. 9단계. 그래픽 시간을 줄였다. 단계별 시간을 재는 기능을 먼저 만들었다(`rnkit_game::apple::follow_passes`·`take_passes`, `RNKIT_PASSES=1`). 10.5ms 중 4.7ms가 점마다 색을 계산하는 한 단계였다.
  - 셰이더를 읽을 때 일부만 바꾼다(`scene_render/lean_shaders.rs`). Bevy를 복사하지 않는다: 반사 장치가 없으면 하늘 지도를 바로 읽기, 해를 등진 면은 그림자 계산 건너뛰기, 맞닿은 그림자는 화면 크기만큼만 걷고 깊이를 한 번만 읽기. 바꾸기 전과 그림 차이는 평균 0.04/255 이하다. Bevy의 글이 바뀌면 `every_edit_finds_its_place`가 실패한다.
  - 해·공기·카메라가 그대로면 하늘 표를 다시 만들지 않는다(`sky_tables.rs`). 0.2ms로 효과는 작다.
  - High에서 맞닿은 그림자 16→8걸음, 여러 장을 겹쳐 다듬을 때 구석 그늘 표본 절반. 확대해서 나란히 보고 차이를 찾지 못했다.
  - 켜져 있는 시뮬레이터가 같은 그래픽 장치를 쓰고 있어 모든 값이 실제보다 크다. 앞뒤 비교만 쓴다.
- 01-02 06:04. 4·9단계. 물리를 코어 여러 개로 나눠 계산한다. 떨어지는 상자 3,000개에서 CPU 16.6→11.7ms, 초당 60→83장이다. 상자 40개인 장면은 그대로다. 모든 물리 세계가 일꾼 스레드 최대 4개를 나눠 쓴다(`playback/body.rs`의 `workers`). 5개부터는 빨라지지 않았다. Rapier에 스레드 수와 상관없이 결과가 같은지 보는 검사가 있고, 우리 쪽 215개 검사도 그대로 통과했다. 웹은 한 개로 계산한다.
- 01-02 06:22. 3·9단계. **반사 프로브**를 만들었다(`Probe3D`, `scene_render/probes.rs`, Studio의 Create 메뉴와 상자 표시). [쓰는 법](studio.ko.md#방-안을-비추게-하기-반사-프로브). 빨간 방의 금속 공으로 검사한다(`a_metal_ball_mirrors_its_room`, 공 가운데 빨강 39→225). Mac에서만 그려 봤다. Windows와 휴대폰은 아직이다.
  - 그리기 명령을 한 줄로 묶으면 빨라질 것이라는 추측은 틀렸다(4.0→4.8ms). 원래대로 두었다.
- 01-02 06:57. 검사. Mac 전체 91묶음 646개 통과. Windows 전체에서 7개가 실패했다. 셰이더를 바꾸는 시스템이 화면 없이 도는 게임에서도 켜진 탓이었고, 3D를 그릴 때만 켜게 고쳤다. 실패한 세 묶음을 다시 돌려 통과했다. 반사 프로브는 Windows(DirectX 12)에서도 Mac과 같은 색(225, 76, 63)이 나왔다. iPhone은 잠겨 있어 확인하지 못했다.
- 01-02 07:27. 9단계. crates.io에 올릴 수 있는지 미리 봤다(올리지 않았다).
  - 우리가 고친 Bevy·wgpu는 crates.io로 받은 사람에게 따라가지 않는다. 고치지 않은 것으로 Mac에서 빌드하고 다섯 장면을 그렸다. 그림 차이는 0.04/255 이하, 200번 열어 색이 틀린 적이 없다. 그래픽 단계별 시간만 빠진다. Windows·iPhone·Android에서는 아직 확인하지 않았다. 고친 것 중에는 DirectX 셰이더, iOS 화면 버퍼, Android 메모리에 관한 것이 있다.
  - 게임 패키지 30개를 꾸러미로 만들었고 소개글이 없던 27개에 채웠다.
  - **막는 것**: `rnkit game`의 모든 명령이 원본 소스 폴더를 찾는다. Studio, 빌드 도구, 에셋 변환기, 프로파일러, 셰이더 도구가 `publish = false`다. crates.io로 도구만 받은 사람은 새 게임도 만들 수 없다.
- 01-02 07:55. 9단계. **원본 소스 없이 `rnkit game`을 쓸 수 있게 했다**(`tools/rnkit/src/game/kit.rs`). 원본 폴더가 있으면 전처럼 그것을 쓰고, 없으면 같은 버전의 패키지를 쓰고 도구는 처음 필요할 때 `~/.rnkit/tools/<버전>`에 한 번 설치한다. 도구 다섯 개를 올릴 수 있게 바꿨다.
  - 올리지 않고 확인했다. `scripts/registry_copy.py`로 이 컴퓨터에 crates.io 사본을 띄우고 패키지 104개를 넣은 뒤, 빈 환경에서 `cargo install rnkit`부터 했다(Mac): 새 게임, 점검, 검사, Mac 빌드와 실행, 게임 코드와 연결한 Studio 창 열기가 됐다.
  - 걸린 시간: 도구 설치 1분 38초, 첫 게임 빌드 5분 14초, 코드와 연결한 Studio 첫 실행 9분 13초. 두 번째부터는 다시 만들지 않는다.
  - 남은 것: **Windows의 Studio는 아직 원본 폴더의 틀 파일이 필요하다**(`windows_launch.rs`). iPhone·Android 빌드와 Windows 전체를 같은 방법으로 확인해야 한다.
- 01-02 08:52. 9단계. **Windows의 Studio도 원본 소스 없이 만든다.** WinUI 틀은 `rnkit-build`, C# 파일은 `rnkit-windows` 꾸러미에서 가져와 빌드 폴더에 놓는다(`windows_launch.rs`). 창 설정 파일을 `src/windows_launch/`로 옮겼다.
  - Windows 11 PC에서 빈 환경으로 처음부터 했다. Mac의 crates.io 사본을 SSH 통로로 연결했다. `cargo install` 190초, 점검 204초(도구 설치 포함), 검사 237초, 게임 빌드 486초, 코드와 연결한 Studio 1,287초. 모두 성공. 이 PC는 작업 4개, 낮은 우선순위로 묶어 둔 값이라 실제보다 느리다. 원격 접속에서는 창을 띄울 수 없어 Studio 창은 열어 보지 못했다.
  - 첫 Studio 빌드를 줄이려고 최적화를 1로 낮춰 봤지만 Mac에서 10분이 넘어 나아지지 않았다. 그대로 둔다.
- 01-02 09:35. 9단계. crates.io 사본으로 휴대폰 빌드도 처음부터 확인했다(Mac, 빈 환경). iPhone용 9분 52초, Android용 8분 16초. Android 앱은 고치지 않은 Bevy로 만들어졌고, Android 16 가상 기기에서 같은 장면의 Mac 그림과 같게 나왔다. 8분 동안 메모리가 늘지 않았다(163.7MB). iPhone 앱은 서명하지 않아 켜 보지 않았다.
  - 새 3D 게임의 첫 화면을 바꿨다. 카메라가 해와 같은 쪽에 있어 그림자와 하늘이 보이지 않았다(`deep.rs.in`).
- 01-02 10:28. 4단계. **물리가 영원히 멈추던 것을 고쳤다.** 몇 시간 전 물리를 코어 여러 개로 나누면서 내가 넣은 버그다. 물리 세계 둘이 같은 순간에 계산되면 일꾼들이 서로를 기다렸다. 게임 하나만 돌 때는 생기지 않는다. Windows 전체 검사가 사다리 검사에서 멈춰 발견했고 Mac에서 46번 중 3번 재현했다.
  - 이제 일꾼 무리는 한 번에 한 세계만 쓰고, 그동안 다른 세계는 스레드 하나로 계산한다(`playback/body/workers.rs`). 같은 검사 400번에서 멈추지 않았다. 12개 세계를 동시에 돌려 결과가 비트까지 같은지 보는 검사(`many_worlds_step_at_once`)를 더했다. 상자 3,000개의 속도는 그대로다(CPU 11.6ms).
- 01-02 10:57. 검사. 물리를 고친 코드로 Mac 82묶음 506개, Windows 85묶음 483개 통과. Windows의 Studio는 파일 하나가 복사되지 않아 처음에 컴파일되지 않았고, 보낸 뒤 99개를 통과했다. Windows에서 그래픽 장치로 그리는 Studio 검사는 이번에 돌리지 않았다.
- 01-02 11:58. **사용자 결정: 다른 엔진과 비교하지 않는다.** 우리가 잰 값만 기준으로 쓴다.
- 01-02 12:01. 6단계. Mac과 Android에서도 게임이 컨트롤러를 흔든다(`rnkit-game-apple`의 `pads`, `rnkit-game-android`의 `shake_pad`). 세 곳에서 컴파일만 확인했고 실제 컨트롤러로는 아직 확인하지 않았다.
- 01-02 14:42. 9단계. **0.4.4를 crates.io에 올리는 중이다**(49개, 새 이름은 10분에 하나). 올리기 전에 찾은 것: 기존 앱에도 Rust 1.97.1을 요구하던 설정(되돌림, 게임 엔진만 1.97.1), 도구가 다음 릴리스에서 빠지던 문제.
  - 홈페이지에 게임 페이지 18쪽과 9개 언어를 만들었다. 패키지가 다 올라간 뒤 공개한다.
  - **Studio를 여는 방법을 바꾼다(0.4.5).** `rnkit studio`로 어디서든 연다. 첫 화면은 시안 **"다"**(왼쪽 최근 프로젝트, 오른쪽 새 프로젝트)로 확정. 시안은 [mockups/studio-start.html](mockups/studio-start.html). 완성된 Studio를 GitHub Releases에서 받고, 안 되면 컴파일한다. 앱 아이콘을 등록한다. 내 코드는 편집하는 동안 뒤에서 컴파일한다.

- 01-02 15:53 홈페이지와 Studio 첫 창 (0.4.5에 들어갈 것)
  - 홈페이지: 섬 데모를 없애고, 커피를 기다리며 구슬 게임을 하는 카페 앱으로 바꿨다. 직접 기울일 수 있고, 별 3개를 모으면 쿠폰이 된다. 아홉 언어, 넓은 화면·태블릿·휴대폰에서 확인. 안쪽 페이지의 세로 선은 메뉴 아래에서 시작하고 메뉴 글자와 20px 떨어진다. 문서 코드 149개 모두 컴파일.
  - Studio 첫 창: 프로젝트 목록·빈 상태·실패 상태를 창 없이 그려서 확인. Create를 눌러 프로젝트가 생기고 편집기로 바뀌며 창이 커지는 것까지 확인(Mac).
  - Windows: 폴더 고르기, 창 키우기, `--start`를 썼다. 컴파일, 시험 4개, 앱 만들기까지 통과. 화면은 아직 눈으로 보지 못했다.
  - 완성된 Studio 내려받기: `rnkit studio`가 릴리스에서 받아 체크섬을 확인하고, 응용 프로그램에 아이콘을 등록하고 연다. 받을 것이 없으면 Mac은 직접 컴파일한다. 묶는 일은 `scripts/studio.py`와 `.github/workflows/studio.yml`(태그 `v*`). GitHub에서는 아직 돌려 보지 않았다.
  - 남은 것: 내 코드를 뒤에서 컴파일하기, 문서에 `rnkit studio` 넣기(0.4.5와 함께), GitHub에서 한 번 돌려 보기.

- 01-02 16:32 서버와 멀티플레이를 엔진에서 뺐다 [사용자 2027-01-02: "패키지 자체가 프론트를 위한 건데 서버까지 제공할 필요가 있나"]
  - 지운 것: `rnkit-game-net`, `rnkit-game-online`, `net`·`net-lightyear`·`net-online` 기능, `rnkit game server`, `--pair`·`--connect`·`--server`·`--multiplayer`, 두 명 템플릿, Studio의 "Two players", 네트워크 프로파일러, 옛 샘플의 로컬 대전, 문서 한 쪽(아홉 언어).
  - 지우기 직전의 코드는 로컬 브랜치 `multiplayer-parts`에 있다. crates.io에는 올라간 적이 없다.
  - 다음에 할 것: 어느 서버에나 연결하는 기능(접속, 내 움직임 먼저 보여 주기, 상대 움직임 잇기).

- 01-02 17:38 멀티플레이를 범용 부품으로 다시 넣었다 (0.4.5) [사용자 2027-01-02: 서버는 아무 언어로 만들어도 상관없고, 멀티플레이 구성은 당연히 돼야 한다. 게임 종류별로 만들지 말고 범용으로]
  - 위치: `crates/rnkit-game/src/net/`. `Link`(WebSocket, UDP, 그 밖의 Tokio 라이브러리), `Peers`(누가 있는지), `Smooth`(사이를 잇기), `Predicted`(먼저 적용하고 나중에 맞추기), `Sent`·`Received`·`Newest`(순서와 유실). 메시지 형식은 정하지 않는다.
  - `Link`만 기능 `net`이 필요하다. 나머지는 항상 있다. `rnkit game add --net`.
  - 확인: 메시지를 전달만 하는 서버로 두 게임이 장면에서 서로 움직임을 봤다(`tests/net.rs`). 만드는 중 오류 하나를 찾아 고쳤다. 연결이 끊길 때 이미 도착한 메시지보다 끊김을 먼저 알렸다.
  - 아직 아닌 것: 격투 게임처럼 상대 입력까지 되감아 계산하는 기능, UDP 암호화.

- 01-02 19:01 0.4.4(47개)와 0.4.5(13개)를 crates.io에 올렸다. main과 rnkit.dev도 같은 코드다. 태그 `v0.4.5`로 GitHub에서 완성된 Studio를 만드는 중이다. 다음은 [전체 점검](audit.ko.md).

- 01-02 19:45 0.4.6을 올렸다. Studio 명령은 `rnkit studio` 하나다. 태그 `v0.4.6`으로 완성본을 만든다(Intel Mac 오류를 고친 커밋).

- 01-02 22:20 사용자가 승인한 기본값 다섯 가지를 바꿨다(0.4.7): 글 줄바꿈, 시계 자리 피하기, 꺼진 단추 흐리게, `text`에 배경과 여백, Mac 너비. 애랑 복사본으로 앞뒤를 비교했다([점검](audit.ko.md)).

- 01-02 23:46 0.4.7과 0.4.8을 올렸다. 0.4.8은 0.4.7의 문제 두 개(맥에서 설정 없는 긴 글이 줄바꿈되지 않음, 일부 패키지만 새것일 때 빌드 실패)를 고친다.

- 01-03 00:50 점검에서 찾은 것을 더 고쳤다(다음 버전): 체크·라디오·스피너의 기본색, `select` 여백과 꺾쇠, 반투명 배경, 둥근 그림, 목록 하나로 된 화면의 안전 영역, 빌드 도구가 없을 때의 안내. 0.4.8의 Studio 완성본 세 가지와 GitHub 검사는 모두 성공했다.

- 01-03 01:52 점검을 이어서 했다: Mac에서 화면을 닫은 뒤의 메모리(키트가 남기는 것 없음), 완성된 게임 도구 내려받기, 플랫폼별 [앱 기능 목록](audit.ko.md#앱-기능-목록-2027-01-03). 목록을 만들다 Windows에 파일 고르기·공유·알림·사진이 없는 것을 찾아 만들었다. 화면으로는 아직 못 봤다.

### 나중에 다듬을 것

- iPhone 강제 재시작(위 기록), 앱 안 게임의 메모리 460MB.
- 광고(AdMob 등).
- 실제 컨트롤러로 확인.
- 코드와 연결한 Studio의 첫 빌드 시간(Mac 9분).
- 반사 프로브를 iPhone에서 확인(`target/claude/roomprobe.sh`).

## 검증 시 주의

이관 전 데모에서 수집한 결과를 이관 후 재검증과 구분한다. 이관 전 Android 데모의 네이티브 메모리 잔차는 원인 미확정이다. [SDK의 500회 측정](android.ko.md)과 앱·장면·계측기가 다르다. iOS 시뮬레이터는 실기기와 구별한다. Windows는 교차 빌드와 실제 실행을 구분한다. 공용 레지스트리 배포 이력도 로컬 경로 의존성과 구분한다.
