// Build this once per preview. Only the helper needs the unstable std API.
#![cfg_attr(
    feature = "output",
    allow(internal_features),
    feature(internal_output_capture)
)]
pub fn capture(output: std::sync::Arc<std::sync::Mutex<Vec<u8>>>) {
    #[cfg(feature = "output")]
    std::io::set_output_capture(Some(output));
    #[cfg(not(feature = "output"))]
    let _ = output;
}
