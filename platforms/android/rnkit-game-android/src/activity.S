// Forward the Rust ABI unchanged. Do not model AndroidApp as a C value.
// Keep the adapter private to the shared object. A project's strong
// android_main takes precedence over this optional NativeActivity entry.
.section .text.rnkit_activity_entry,"ax",%progbits
.p2align 2
.weak android_main
.type android_main,%function
.hidden rnkit_game_android_embedded_entry
android_main:
#if defined(__aarch64__) || defined(__arm__)
    b rnkit_game_android_embedded_entry
#elif defined(__i386__) || defined(__x86_64__)
    jmp rnkit_game_android_embedded_entry
#else
#error Unsupported Android ABI
#endif
.size android_main, .-android_main
.section .note.GNU-stack,"",%progbits
