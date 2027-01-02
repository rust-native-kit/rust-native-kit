# 렌더링 도중과 게임뷰 종료 시의 자원 관리

## 게임마다 셰이더 핸들 보관하기

두 패키지는 Bevy의 같은 커밋 `a0577b5c6a7b208719dd761c5c6a7a539e472a97`에서 배포한 0.20.1 소스를 사용한다. 2026-12-30에 RNKit에서 셰이더 수명만 변경했다. Cargo가 이 저장소의 소스를 사용하도록 워크스페이스 최상위와 새 프로젝트의 `[patch.crates-io]`에 경로를 지정한다. 3D 템플릿도 `scene-ui`를 켜면 2D HUD가 필요하므로 세 경로를 모두 등록한다. 3D만 쓰는 기본 빌드는 이 경로 등록으로 2D 렌더러를 켜지 않는다.

| 패키지 | 기존 동작 | 변경한 범위 |
|---|---|---|
| [bevy_shader](bevy_shader/README.md) | 라이브러리마다 임베디드 셰이더를 읽고 `mem::forget` 호출 | [매크로](bevy_shader/src/lib.rs)가 앱의 메인 월드에 강한 핸들을 보관한다. |
| [bevy_sprite_render](https://crates.io/crates/bevy_sprite_render/0.20.1) | 장치의 버퍼 지원 여부에 따라 만드는 `bindings.wesl`이 같은 방식으로 남는다. | [load_mesh2d_bindings](bevy_sprite_render/src/mesh2d/mesh.rs)가 해당 장치의 렌더 월드에 강한 핸들을 보관한다. |

`bevy_sprite_render`의 crates.io 아카이브 SHA-256은 `992e4dd140c8961242c164d6b458c7b53b6e983c4601baac2714fc2083cbe2b8`이다. 원본의 [MIT](bevy_sprite_render/LICENSE-MIT)와 [Apache-2.0](bevy_sprite_render/LICENSE-APACHE) 라이선스를 포함한다. 두 패키지의 로컬 출판은 껐다. GPU 드라이버와 셰이더 소스에는 변경이 없다.

## Android에서 Vulkan 명령 버퍼 반환하기

[wgpu-hal 30.0.2](https://crates.io/crates/wgpu-hal/30.0.2) 아카이브의 SHA-256은 `a57452fe453658e141aafdb09de1028afa498805fab518238ddf372a518813ff`이다. 원본의 [MIT](wgpu-hal/LICENSE.MIT)와 [Apache-2.0](wgpu-hal/LICENSE.APACHE) 라이선스를 보관한다. 정규화된 매니페스트에서 외부 배포를 끄고 예제 타깃을 제외했다. 상위 wgpu, wgpu-core와 Naga는 레지스트리 버전을 사용한다.

[Vulkan 명세](https://docs.vulkan.org/spec/latest/chapters/cmdbuffers.html#vkDestroyCommandPool)에 따라 풀을 파괴하면 기존 명령 버퍼도 정리된다. 원본 wgpu-hal은 이 동작을 사용한다. 이번 Android 에뮬레이터의 그래픽 드라이버에서는 이 경로로 종료할 때 게스트 측 버퍼 할당이 반복해서 남았다. 동일한 드라이버에서 개별 버퍼를 먼저 일괄 반환하는 경로와 비교했다.

- [명령 버퍼 할당](wgpu-hal/src/vulkan/command.rs)에서 Android일 때만 풀에 새로 만든 핸들을 기록한다. 프레임별 재사용이나 풀 초기화는 목록을 늘리지 않는다. [인코더 생성](wgpu-hal/src/vulkan/device.rs) 시 목록은 비어 있다.
- [CommandEncoder 종료](wgpu-hal/src/vulkan/mod.rs)에서 GPU가 더 이상 참조하지 않는 시점에, 비어 있지 않은 목록에 한해 [vkFreeCommandBuffers](https://docs.vulkan.org/refpages/latest/refpages/source/vkFreeCommandBuffers.html)를 한 번 호출하고 풀을 파괴한다. 게스트 렌더링 환경에 따라 어댑터 이름이 달라질 수 있어 Android의 Vulkan 경로에 공통으로 적용했다. Android 기기에서의 추가 비용은 실기기 검사가 필요하다.
- 버전을 바꿀 때 명령 버퍼 할당과 해제 위치를 전부 대조한다. 상위 코드에 개별 해제가 들어오면 이 목록을 그대로 두면 안 된다. 중복 해제를 피하도록 로컬 변경을 제거하고 단독 Vulkan 검사, 단일 게임의 장치 재생성, 두 번째 게임을 반복해서 닫는 검사와 홈 복귀를 다시 실행한다.

## Android 에뮬레이터에서 디스크립터 풀이 커지는 경우

한 게임을 계속 그리면 그래픽 자원을 셰이더에 연결하기 위해 디스크립터 세트를 반복해서 할당한다. Android API 36 에뮬레이터의 Vulkan 드라이버에서는 [세트 반환](https://docs.vulkan.org/refpages/latest/refpages/source/vkFreeDescriptorSets.html)과 [풀 초기화](https://docs.vulkan.org/refpages/latest/refpages/source/vkResetDescriptorPool.html) 후에도 관련 할당량이 늘었다. 게임과 독립된 실험에서 풀을 [파괴](https://docs.vulkan.org/refpages/latest/refpages/source/vkDestroyDescriptorPool.html)하면 사용량이 다시 내려갔다. 실험 조건과 수치는 [검증 기록](../VALIDATION.ko.md)에 있다.

- [디스크립터 할당기](wgpu-hal/src/vulkan/descriptor.rs)는 Android 시스템 속성에서 `ro.hardware.vulkan=ranchu`와 `ro.kernel.qemu=1`을 모두 확인한 경우에만 풀 교체를 활성화한다. 기기 전체의 할당 제한을 따로 관리하는 update-after-bind 풀은 제외한다. 명령 버퍼를 반환하는 앞의 변경과 적용 범위가 다르다.
- 4,096회 할당 후 풀에 남은 약 256KiB를 기준으로 풀당 증가분을 약 64KiB 규모로 줄이기 위해 1,024회를 선택했다. 이는 같은 증가율을 가정한 추산이다. 한 풀에서 세트를 총 1,024회 할당하면 신규 요청을 다른 풀로 넘긴다. 한꺼번에 사용할 수 있는 세트 개수는 기존 설정을 따른다.
- 이미 사용 중인 세트에는 원래 풀의 인덱스가 필요하다. 마지막 세트가 반환될 때까지 그 풀을 유지하고 남은 슬롯을 할당 가능 개수에서 제외한다. 비어 있는 풀을 다시 쓰게 되면 같은 용량의 새 풀을 먼저 만든 뒤 교체한다. 새 풀 생성에 실패하면 기존 풀과 집계를 유지한다.
- 단위 테스트는 일부 세트가 남은 풀의 재사용 방지, 교체 시 남은 용량의 일관성, 일반 환경의 재사용 경로를 확인한다. 에뮬레이터나 wgpu-hal 버전 변경 시 동일한 단독 실험과 장시간 렌더링 검사를 반복한다. 풀당 누적 증가가 재현되지 않으면 이 호환성 코드를 제거한다.

## 확인 방법

저장소 루트에서 `target/debug/rnkit game test --vendor`를 실행한다. [독립 워크스페이스](Cargo.toml)와 [잠금 파일](Cargo.lock)을 사용해 세 패키지의 라이브러리 단위 테스트를 현재 호스트에서 실행한다. `--full --vendor`로 실행하면 게임 워크스페이스도 이어서 검사한다. Android 에뮬레이터의 실제 동작은 아래 모바일 검사로 따로 확인한다.

1. 게임 디렉터리에서 `cargo tree --locked -i bevy_shader`와 `cargo tree --locked -i bevy_sprite_render`, `cargo tree --locked -i wgpu-hal`로 소스 위치를 확인한다.
2. `cargo test --locked -p rnkit-game --lib shader_lifetime`으로 첫 뷰가 열린 채 두 번째 뷰를 닫고, 마지막에 첫 뷰도 닫는다. 이 검사는 GPU 없이 공용 라이브러리의 강한 핸들을 추적한다.
3. GPU가 있는 개발 기기에서 `cargo test --locked --workspace --all-features --test shader_gpu -- --ignored`를 실행한다. [실제 렌더러 검사](../tests/shader_gpu.rs)는 장치를 초기화한 뒤 공용 `utils.wesl`과 2D 메시의 `bindings.wesl`을 각각 약한 참조로 관찰한다. 첫 번째 게임을 둔 채 다른 게임을 여덟 번 열고 닫은 다음 마지막 게임까지 해제한다.
4. [실행 검증](../VALIDATION.ko.md)에서 실제로 그린 뒤 앱을 해제한 두 모바일 환경의 수치를 확인한다. 화면만 숨기는 실험으로 이 경로를 대체할 수 없다.
5. Bevy를 올릴 때 두 호출부를 확인한다. 상위 버전이 같은 소유권을 보장하면 해당 패치와 CLI 템플릿 항목을 함께 제거하고 잠금 파일, 수명 검사와 두 샘플의 렌더링 결과를 다시 확인한다.

## macOS에서 셰이더를 나눠 만들기

2026-12-31. [bevy_render 0.20.1](https://crates.io/crates/bevy_render/0.20.1)은 macOS에서만 파이프라인을 렌더 스레드에서 하나씩 만든다. iOS를 포함한 다른 시스템에서는 작업 스레드로 넘긴다. macOS를 뺀 이유는 소스에 적혀 있지 않다. 아카이브의 SHA-256은 `0c74591faf8ff1b84beb59e93f05b233a03c62d1cbc446874bd2231b72dde184`이다. 원본의 [MIT](bevy_render/LICENSE-MIT)와 [Apache-2.0](bevy_render/LICENSE-APACHE) 라이선스를 포함하고 로컬 출판은 껐다.

- [create_pipeline_task](bevy_render/src/render_resource/pipeline_cache.rs)의 조건에서 macOS를 뺐다. 공용 작업 스레드(보통 두 개) 대신 파이프라인 전용 스레드를 쓴다. 논리 코어 수에서 둘을 뺀 만큼, 최대 8개다. 일이 없으면 잠든다. Windows와 모바일에도 적용된다.
- 효과와 측정값은 [품질 문서](../../docs/game/quality.ko.md#처음-실행하는-시간)에 있다. 셰이더 저장소를 비운 시작 20회와 만드는 도중의 종료 12회에서 멈춤이나 충돌이 없었다.
- Bevy를 올릴 때 macOS도 나눠 만들면 이 패치를 제거한다. 패치가 없는 프로젝트도 빌드되며 처음 실행만 느리다.

## DirectX의 새 셰이더 번역기 찾기

2027-01-01. 원본은 현재 작업 폴더에서만 `dxcompiler.dll`을 찾는다. [WgpuSettings의 기본값](bevy_render/src/settings.rs)이 실행 파일 옆에서 찾도록 바꿨다. `WGPU_DX12_COMPILER`를 정하면 그 값을 따른다. 효과는 [품질 문서](../../docs/game/quality.ko.md#directx의-셰이더-번역기)에 있다.

## iOS에서 화면 버퍼를 늦게 받기

2027-01-01. 원본은 그리기 전에 화면 버퍼를 받는다. 버퍼가 모두 쓰이는 중이면 거기서 기다리므로 GPU가 늦게 시작한다. iOS에서는 [window/mod.rs](bevy_render/src/view/window/mod.rs)의 `RNKIT_LATE`가 장면을 같은 크기의 그림에 그리게 하고, [제출 뒤](bevy_render/src/renderer/mod.rs)에 버퍼를 받아 복사한다. 화면 크기의 그림 한 장과 복사 한 번이 늘어난다. 그리는 동안 `swap_chain_texture`는 비어 있다. 표시 시각은 `Queue::rnkit_on_next_presented`로 받는다. Mac, Windows와 Android는 바꾸지 않았다. 효과는 [품질 문서](../../docs/game/quality.ko.md#아이폰-17에서-잰-값)에 있다.

## 보이는 물체 목록의 메모리 다시 쓰기

2027-01-01. 원본은 [update_cpu_culled_entities](bevy_render/src/view/visibility/mod.rs)에서 화면과 그림자마다 목록을 장마다 새로 만든다. 지난 장의 목록을 비워 다시 쓴다. 결과는 같다.

## 번역한 셰이더 남기기

2027-01-01. 원본은 DirectX 번역 결과를 장치마다 두고 장치와 함께 버린다. [rnkit_shaders.rs](wgpu-hal/src/dx12/rnkit_shaders.rs)가 프로세스 전체와 디스크에 남긴다. 번역기와 그 버전, 원문, 진입점, 단계, 디버그 여부로 찾는다. 파일마다 확인 값을 붙여 깨진 파일은 쓰지 않는다. 원본에 같은 기능이 생기면 제거한다.

## 그래픽 메모리를 작은 단위로 잡기

2027-01-01. [WgpuSettings의 기본값](bevy_render/src/settings.rs)에서 `memory_hints`를 `Performance`에서 `MemoryUsage`로 바꿨다. DX12와 Vulkan이 메모리를 128MB 대신 8MB 단위부터 잡는다. 게임이 `memory_hints`를 직접 정하면 그 값을 따른다. 측정값은 [품질 문서](../../docs/game/quality.ko.md#windows에서-잡아-두는-메모리)에 있다. Bevy를 올릴 때 두 값의 메모리와 프레임 시간을 다시 비교한다.

## Metal 표시 시각 관찰

2026-12-30. wgpu-hal 30.0.2의 공개 Metal 텍스처는 MTLTexture를 노출한다. [실제 표시 콜백](https://developer.apple.com/documentation/metal/mtldrawable/addpresentedhandler(_:))을 받으려면 MTLDrawable에 접근해야 한다. [SurfaceTexture](wgpu-hal/src/metal/mod.rs)가 소유한 drawable을 같은 구조체 안의 Texture로 이동했다. 일반 텍스처에서는 비어 있다. 표면 프레임의 소유자 수와 제출 순서는 유지한다. 모든 Metal 텍스처에 선택적 포인터 한 칸이 추가된다.

- `rnkit_on_presented`는 OS 버전과 실제 drawable의 `addPresentedHandler:`, `presentedTime` 지원을 모두 확인한다. 2026-12-31 iOS 26.2 시뮬레이터에서 첫 메서드를 호출하자 Objective-C 예외가 발생해 종료되는 것을 재현했다. 둘 중 하나라도 없으면 블록을 만들지 않고 미지원으로 반환한다. [Apple 어댑터](../../platforms/apple/rnkit-game-apple/src/present.rs)는 콜백에서 측정 배열의 한 칸에 시각만 기록한다. 앱, 뷰, 텍스처와 drawable을 캡처하지 않는다. 앱이 요청하지 않으면 추가 핸들러를 생성하지 않는다.
- 공개 wgpu에서 프레임별 표시 시각 또는 원래의 drawable을 제공하면 패치를 제거하고 어댑터를 교체한다. 패치가 없는 경우 원본 wgpu-hal에서도 같은 앱을 빌드할 수 있으며 표시 시각은 미측정으로 남는다. 검증 절차는 [측정 문서](../../docs/game/timing.ko.md)에 있다.

## Metal 실행 시각 관찰

2026-12-31. `Texture::rnkit_observe_gpu`를 추가했다. 등록하면 [제출하는 명령 버퍼](wgpu-hal/src/metal/mod.rs)마다 완료 핸들러를 달아 `GPUStartTime`과 `GPUEndTime`을 전달한다. 핸들러는 명령 버퍼를 보관하지 않고 두 시각만 꺼낸다. 프로세스 전체에서 한 번에 하나의 기록만 쓴다. 등록하지 않으면 제출마다 원자 변수 하나를 읽는다. 표시와 대기용 내부 명령 버퍼는 제외한다. 패치가 없는 wgpu-hal에서도 [어댑터](../../platforms/apple/rnkit-game-apple/src/present.rs)가 미지원으로 처리해 빌드된다. 공개 wgpu에서 제출별 실행 시각을 제공하면 제거한다.

2027-01-01. `Queue::rnkit_busy`는 그 큐의 GPU가 일한 시간을 초로 더한다. 처음 물어본 뒤부터 제출마다 완료 핸들러가 하나 늘어난다. 자동 해상도가 쓴다.

## DirectX와 Vulkan 실행 시각 관찰

2027-01-01. 두 방식의 `Queue`에 `rnkit_observe_gpu`를 추가했다. 기록 중에만 제출하는 명령의 앞뒤에 시각을 적는 짧은 명령 목록을 끼운다([DirectX](wgpu-hal/src/dx12/rnkit_times.rs), [Vulkan](wgpu-hal/src/vulkan/rnkit_times.rs)). 목록 64쌍을 처음 한 번 만들어 다시 쓰며, 모두 사용 중이면 그 제출은 기록하지 않는다. 완료 여부는 다음 제출 때 기다리지 않고 확인하고, 기록을 멈출 때만 남은 작업을 기다린다. 기록하지 않으면 제출마다 원자 변수 하나를 읽는다.

- DirectX는 `GetClockCalibration`으로, Vulkan은 `VK_KHR_calibrated_timestamps`나 `VK_EXT_calibrated_timestamps`로 CPU 시계에 맞춘다. Vulkan 장치가 지원하면 이 확장을 항상 켠다. 지원하지 않으면 GPU 시각만 비어 있다.
- Vulkan은 완료를 알기 위해 기록 중에 빈 제출을 하나 더 한다.
- 공개 wgpu에서 제출별 실행 시각을 CPU 시계로 제공하면 제거한다. 패치가 없는 wgpu-hal에서도 연결 코드([Windows](../../platforms/windows/rnkit-game-windows/src/times.rs), [Android](../../platforms/android/rnkit-game-android/src/present.rs))는 빌드되고 GPU 시각만 비어 있다.

## Android Vulkan 표시 시각 관찰

2026-12-30. Bevy의 창 시스템이 소유한 스왑체인에서 [VK_GOOGLE_display_timing](https://docs.vulkan.org/refpages/latest/refpages/source/VK_GOOGLE_display_timing.html)의 결과를 읽는다. Bevy의 공개 창 컴포넌트를 통해 확보할 수 있는 표면 텍스처에 한 번만 요청을 등록한다. Android의 Vulkan 텍스처에는 선택적 등록 레코드가 추가된다. 일반 플레이에서는 히스토리 버퍼나 Vulkan 조회를 사용하지 않는다. 요청이 있는 스왑체인은 다음 조건을 따른다.

- 장치에서 실제로 활성화한 확장만 사용한다. 외부에서 앱이 직접 지정한 표시 시각을 변경하지 않는다. 스왑체인별로 ID를 생성하고 기기에 타이밍을 강요하지 않는다.
- 표면을 제출할 때 요청 기록이 남아 있으면 한 번에 최대 32개의 타임스탬프를 읽는다. 한 스왑체인에 미도착 요청을 최대 64개까지 유지한다. 마지막 요청 뒤 64프레임이 지나도 오지 않은 표본은 비운다. 화면을 교체하면 이전 요청은 새 화면에 쓰이지 않는다.
- 실제 시각이 0이거나 ID 대조가 불가능하면 표시로 세지 않는다. 일부 제조사와 운영체제에서 이 기능을 지원하지 않을 수 있다. [공통 측정 계약](../../docs/game/timing.ko.md)을 적용한다. Vulkan의 실제 프레젠테이션과 렌더러 CPU 구간을 각각 보고한다.
- 공개 wgpu / Bevy에서 화면별 실제 표시 기록을 제공하면 이 후크를 제거한다. 독립 프로젝트에서 원본 wgpu-hal로 바뀌어도 계측 외의 기능은 유지해야 한다.

## 물체 자료가 자리 밖에 쓰이지 않게 하기

2027-01-02. bevy_pbr 0.20.1은 GPU에서 물체 자료를 세 단계로 만든다. `bin unpacking`과 `uniform allocation`이 쓸 자리와 개수를 정하고(`early_instance_count = 0`), `mesh preprocessing`이 그 자리에 쓴다. 앞 단계는 셰이더가 준비되지 않으면 그냥 돌아간다. 뒤 단계는 이를 확인하지 않는다. 셰이더를 나눠 만드는 동안 뒤 단계만 먼저 준비되면 개수가 프레임마다 쌓여 다른 버퍼를 덮어쓴다. 재질 표가 덮이면 색이 틀리고, 기기에 따라 GPU가 멈출 수 있다.

- [pipeline_cache.rs](bevy_render/src/render_resource/pipeline_cache.rs)의 `get_compute_pipeline`은 이름이 `uniform allocation`·`bin unpacking`으로 시작하는 파이프라인이 모두 준비될 때까지 `mesh preprocessing`에 `None`을 준다.
- iOS와 Windows처럼 원래 나눠 만드는 시스템에서는 패치 없는 Bevy에도 있는 문제다. Bevy를 올릴 때 `early_gpu_preprocess`가 앞 단계를 기다리면 이 패치를 제거한다.
- 확인은 `cargo test -p rnkit-game --test views_gpu -- --ignored white_stays_white`.

## 멈춘 GPU를 끝없이 기다리지 않기

2027-01-02. wgpu는 큐를 없앨 때 남은 일이 끝나기를 기다린다. Metal의 `waitUntilCompleted`에는 시간 제한이 없어, GPU가 멈추면 게임 화면을 닫는 메인 스레드도 영원히 멈춘다. [metal/mod.rs](wgpu-hal/src/metal/mod.rs)의 `wait_for_idle`은 5초가 지나면 장치를 잃은 것으로 알린다. 01-01의 iPhone 기록에서 메인 스레드와 Metal의 제출 스레드가 이 모양으로 멈춰 있었다.

## 그리는 단계마다 걸린 시간

2027-01-02. `Queue::rnkit_follow_passes`와 `rnkit_take_passes`를 추가했다([rnkit_passes.rs](wgpu-hal/src/metal/rnkit_passes.rs)). 켜 둔 동안 시각을 따로 적지 않는 모든 단계의 시작과 끝을 Metal의 카운터 버퍼 하나에 적는다. 두 번 읽는 사이에 2,048단계까지 들어간다. 꺼져 있으면 단계마다 원자 변수 하나를 읽는다. 패치가 없는 wgpu-hal에서는 `follow_passes`가 false를 돌려준다. 공개 wgpu가 Apple에서 단계별 시각을 쉽게 제공하면 제거한다.
