package dev.rnkit.scenario;

import android.app.Activity;
import android.graphics.Bitmap;
import android.graphics.Rect;
import android.os.Handler;
import android.os.Looper;
import android.view.PixelCopy;
import android.view.View;
import android.view.Window;
import android.view.WindowManager;
import java.io.File;
import java.io.FileOutputStream;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;

// This helper only exists in a test APK signed with the debug key. Read the
// app's own window surface. Do not use display capture or device screenshots.
final class Snapshot {
    private final CountDownLatch ready = new CountDownLatch(1);
    private Bitmap image;
    private String code = "ENVIRONMENT";

    private void copy(Activity owner, Rect bounds) {
        try {
            if (owner == null || owner.isDestroyed() || !owner.hasWindowFocus()) {
                code = "UNSUPPORTED";
                return;
            }
            Window window = owner.getWindow();
            if ((window.getAttributes().flags & WindowManager.LayoutParams.FLAG_SECURE) != 0) {
                code = "UNSUPPORTED";
                return;
            }
            View decor = window.getDecorView();
            Rect area = new Rect(0, 0, decor.getWidth(), decor.getHeight());
            if (bounds != null) {
                int[] origin = new int[2];
                decor.getLocationOnScreen(origin);
                bounds.offset(-origin[0], -origin[1]);
                if (!area.contains(bounds)) {
                    code = "UNSUPPORTED";
                    return;
                }
                area = bounds;
            }
            int w = area.width(), h = area.height();
            if (w <= 0 || h <= 0 || w > 8192 || h > 8192 || w * h > 16 * 1024 * 1024) {
                code = "UNSUPPORTED";
                return;
            }
            image = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888);
            PixelCopy.request(window, area, image, result -> {
                if (result == PixelCopy.SUCCESS) code = "OK";
                ready.countDown();
            }, new Handler(Looper.getMainLooper()));
        } catch (RuntimeException e) {
            ready.countDown();
        } finally {
            if (image == null) ready.countDown();
        }
    }

    String save(Scenario runner, Rect bounds, File file) throws Exception {
        runner.waitForIdleSync();
        runner.runOnMainSync(() -> copy(runner.current, bounds));
        if (!ready.await(5, TimeUnit.SECONDS)) return "ENVIRONMENT";
        try {
            if (!code.equals("OK")) return code;
            if (!file.createNewFile()) return "ENVIRONMENT";
            try (FileOutputStream output = new FileOutputStream(file)) {
                return image.compress(Bitmap.CompressFormat.PNG, 100, output) ? "OK" : "ENVIRONMENT";
            }
        } finally {
            if (image != null) image.recycle();
        }
    }
}
