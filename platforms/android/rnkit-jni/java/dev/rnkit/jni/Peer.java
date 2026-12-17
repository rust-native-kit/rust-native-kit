package dev.rnkit.jni;

import java.util.concurrent.atomic.AtomicLong;

/**
 * Holds the address of the Rust value of an object whose class Rust wrote, and zero once the
 * value is dropped. The object holds this, so Java drops the value after the object.
 * The crate carries this class compiled. Build it again with `java/build.sh`.
 */
final class Peer extends AtomicLong {
    Peer(long handle) {
        super(handle);
    }

    @Override
    @SuppressWarnings("deprecation")
    protected void finalize() {
        long handle = getAndSet(0);
        if (handle != 0) {
            Callback.drop(handle);
        }
    }
}
