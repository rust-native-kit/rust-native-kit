/// Run examples/counter/photos.py on the host. Android can use adb reverse.
pub fn photo_urls() -> Vec<String> {
    (0..16)
        .map(|i| format!("http://127.0.0.1:18637/photo/{i}.png"))
        .collect()
}
