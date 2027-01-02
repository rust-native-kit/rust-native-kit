<!-- english: d2f213615e54 -->
# 视频、声音与录制

`rnkit-media` 包用各平台的播放器播放影片和声音，并录制麦克风。

| 平台 | 播放器 | 画面 | 录音 |
| --- | --- | --- | --- |
| iOS | `AVPlayer` | `AVPlayerViewController` | `AVAudioRecorder` |
| macOS | `AVPlayer` | `AVPlayerView` | `AVAudioRecorder` |
| Android | Media3 `ExoPlayer` | `PlayerView` | `MediaRecorder` |
| Windows | `MediaPlayer` | `MediaPlayerElement` | `MediaCapture` |
| Web | `<video>` | `<video>` | `MediaRecorder` |

%%code 1%%

## 播放影片

%%code 2%%

`player()` 属于创建它的界面，界面关闭时停止。`load` 打开文件并等待。设备上的文件使用 `Media::file(path)`。

| 调用 | |
| --- | --- |
| `play`、`pause`、`toggle` | 播放结束后再调用 `play`，会从头开始 |
| `seek(seconds)` | |
| `volume(0.0..=1.0)` | iPhone 上的浏览器会忽略它 |
| `rate(0.25..=4.0)` | 音调保持不变 |
| `repeat(true)` | 播放结束后重新开始 |

画面自带系统的控制按钮。用 `.controls(false)` 可以隐藏它们，换成你自己的。`bind_controls` 和 `bind_fit` 会跟随状态。同一个播放器同时只能显示在一个地方。

## 播放声音

只播放声音时，不放 `video` 就行：

%%code 3%%

## 跟踪播放状态

`status()` 让视图保持最新，播放时大约每秒更新四次：

- `state`：`Idle`、`Loading`、`Playing`、`Paused`、`Ended` 或 `Failed`
- `position`、`duration` 和 `buffered`，以秒为单位。文件打开之前和播放直播流时，`duration` 为 `None`
- `error`：系统给出的说明，供排查问题的人使用，不适合直接显示给观众

用户与页面交互之前，浏览器不会播放声音。这时 `error` 包含原因，播放器保持暂停。

## 录音

%%code 4%%

%%code 5%%

`start` 会在需要时请求麦克风权限，用户拒绝时返回 `MediaError::Denied`。`status().level` 从 0 到 1，可用于音量表，每秒大约更新十次。`cancel` 会丢弃录音，关闭界面也一样。

文件是 M4A 中的 AAC，放在应用的临时文件中，所以要保留它，请移动或上传。在浏览器中，`path` 是 `blob:` 地址，`mime` 说明格式，可能是 WebM。

在 Windows 上，能否使用麦克风由系统的隐私设置决定。被拒绝时，`start` 返回 `MediaError::Denied`。`level` 显示默认麦克风的音量。

## 应用在后台时

- **iOS**：播放器暂停。系统挂起应用后，录音不再增长。
- **Android**：播放器暂停。来电、其他播放器开始播放或拔出耳机时，也会暂停。对于一直在后台的应用，Android 会让麦克风静音。
- **macOS、Windows、Web**：声音继续播放。

需要麦克风采样、应用生成的声音或用像素制作影片，参见 [`rnkit-av`](./av.md)。

后台播放、锁屏控制、字幕、自定义画中画和受保护的影片，不在这个包的范围内。能播放哪些文件取决于系统，最稳妥的是 H.264 和 AAC 编码的 MP4。HLS 可以在 iOS、macOS 和 Android 上播放。在 Windows 和浏览器中，请先测试你的流。
