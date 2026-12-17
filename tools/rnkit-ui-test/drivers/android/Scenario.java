package dev.rnkit.scenario;

import android.accessibilityservice.AccessibilityServiceInfo;
import android.app.Activity;
import android.app.Instrumentation;
import android.app.UiAutomation;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ApplicationInfo;
import android.graphics.Rect;
import android.os.Build;
import android.os.Bundle;
import android.os.SystemClock;
import android.view.accessibility.AccessibilityNodeInfo;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import org.json.JSONArray;
import org.json.JSONObject;

// A separate test-only APK normally instruments itself. Explicit snapshots
// require a matching debug signature and access to the app's Window.
public final class Scenario extends Instrumentation {
    private UiAutomation ui;
    private String app;
    private int completed;
    private int count;
    private final JSONArray measured = new JSONArray();

    private String capture;
    Activity current;

    @Override public void callActivityOnResume(Activity activity) {
        super.callActivityOnResume(activity);
        current = activity;
    }

    @Override public void callActivityOnPause(Activity activity) {
        if (current == activity) current = null;
        super.callActivityOnPause(activity);
    }

    private void launch(String token) {
        Context context = getTargetContext();
        if (!token.matches("[a-zA-Z0-9]+") || !context.getPackageName().equals(app) ||
            (context.getApplicationInfo().flags & ApplicationInfo.FLAG_DEBUGGABLE) == 0)
            throw new IllegalStateException();
        Intent intent = context.getPackageManager().getLaunchIntentForPackage(app);
        if (intent == null || intent.getComponent() == null ||
            !app.equals(intent.getComponent().getPackageName())) throw new IllegalStateException();
        capture = token;
        startActivitySync(intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
        waitForIdleSync();
    }

    private String snapshot(Rect bounds) throws Exception {
        if (capture == null) return "UNSUPPORTED";
        File file = new File(getTargetContext().getCacheDir(), "rnkit-" + capture + "-" + completed + ".png");
        return new Snapshot().save(this, bounds, file);
    }

    @Override public void onCreate(Bundle args) {
        super.onCreate(args);
        start();
    }

    @Override public void onStart() {
        String code;
        try {
            ui = getUiAutomation(UiAutomation.FLAG_DONT_SUPPRESS_ACCESSIBILITY_SERVICES);
            AccessibilityServiceInfo info = ui.getServiceInfo();
            info.flags |= AccessibilityServiceInfo.FLAG_REPORT_VIEW_IDS;
            ui.setServiceInfo(info);
            JSONObject request;
            try (InputStream file = getContext().getAssets().open("request.json")) {
                ByteArrayOutputStream data = new ByteArrayOutputStream();
                byte[] buffer = new byte[8192];
                for (int n; (n = file.read(buffer)) > 0;) data.write(buffer, 0, n);
                request = new JSONObject(new String(data.toByteArray(), StandardCharsets.UTF_8));
            }
            app = request.getString("app");
            if (!request.isNull("capture")) launch(request.getString("capture"));
            JSONArray steps = request.getJSONArray("steps");
            code = "OK";
            for (; completed < steps.length(); completed++) {
                code = observe(steps.getJSONObject(completed));
                if (!code.equals("OK")) break;
            }
        } catch (Exception error) {
            // Never put editor values, the view tree or test data in the report.
            code = "ENVIRONMENT";
        }
        Bundle result = new Bundle();
        result.putString("rnkit", "{\"code\":\"" + code + "\",\"completed\":" + completed
            + ",\"measured\":" + measured
            + ",\"matches\":" + count + ",\"version\":\"" + Build.VERSION.SDK_INT + "\"}");
        finish(Activity.RESULT_OK, result);
    }

    private static String text(CharSequence s) {
        return s == null ? "" : s.toString();
    }

    private static boolean matches(AccessibilityNodeInfo node, String action, String expected, String id) {
        if (!node.isVisibleToUser() || (id != null && !id.equals(node.getViewIdResourceName())))
            return false;
        if (action.equals("measure") || action.equals("snapshot") || action.equals("scroll")) return true;
        if (action.equals("submit") || action.equals("fill") || action.equals("value") || action.equals("focused"))
            return node.isEditable() && !node.isPassword();
        String title = text(node.getText());
        if (action.equals("text"))
            return !node.isEditable() && expected.equals(title);
        if (!text(node.getClassName()).endsWith("Button")) return false;
        String label = text(node.getContentDescription());
        return expected.equals(label.isEmpty() ? title : label);
    }

    @SuppressWarnings("deprecation") // recycle is required before API 33
    private void collect(AccessibilityNodeInfo node, String action, String value, String id,
                         ArrayList<AccessibilityNodeInfo> hits, int depth) {
        if (node == null) return;
        boolean keep = false;
        try {
            if (!app.contentEquals(text(node.getPackageName()))) return;
            if (depth > 128) throw new IllegalStateException();
            if (matches(node, action, value, id)) {
                hits.add(node);
                keep = true;
            }
            for (int i = 0, n = node.getChildCount(); i < n && hits.size() < 2; i++)
                collect(node.getChild(i), action, value, id, hits, depth + 1);
        } finally {
            if (!keep) node.recycle();
        }
    }

    // Node bounds are physical pixels. Convert the delta once, after subtraction,
    // so that rounding at a fractional display density does not accumulate.
    private static int edge(AccessibilityNodeInfo node, int index) {
        Rect box = new Rect();
        node.getBoundsInScreen(box);
        switch (index) {
            case 0: return box.left;
            case 1: return box.top;
            case 2: return box.right;
            case 3: return box.bottom;
            default: throw new IllegalArgumentException();
        }
    }

    @SuppressWarnings("deprecation")
    private String measure(JSONObject step) throws Exception {
        String id = step.getString("id"), other = step.getString("value");
        JSONObject rule = step.getJSONObject("measure");
        float density = getContext().getResources().getDisplayMetrics().density;
        long end = SystemClock.uptimeMillis() + 12000;
        ArrayList<AccessibilityNodeInfo> targets = new ArrayList<>();
        ArrayList<AccessibilityNodeInfo> anchors = id.equals(other) ? targets : new ArrayList<>();
        for (;;) {
            if (Build.VERSION.SDK_INT >= 33) ui.clearCache();
            try {
                collect(ui.getRootInActiveWindow(), "measure", "", id, targets, 0);
                if (anchors != targets)
                    collect(ui.getRootInActiveWindow(), "measure", "", other, anchors, 0);
                count = Math.max(targets.size(), anchors.size());
                if (count > 1) return "AMBIGUOUS";
                if (!targets.isEmpty() && !anchors.isEmpty() &&
                        targets.get(0).getWindowId() == anchors.get(0).getWindowId()) {
                    double delta = edge(targets.get(0), rule.getInt("to")) -
                        (double)edge(anchors.get(0), rule.getInt("from"));
                    double actual = delta / density;
                    boolean ok = Math.abs(actual - rule.getInt("expected")) <= rule.getInt("tolerance");
                    if (ok || SystemClock.uptimeMillis() >= end) {
                        measured.put(actual);
                        return ok ? "OK" : "LAYOUT";
                    }
                } else if (SystemClock.uptimeMillis() >= end) {
                    count = 0;
                    return "MISSING";
                }
            } finally {
                for (AccessibilityNodeInfo node : targets) node.recycle();
                targets.clear();
                for (AccessibilityNodeInfo node : anchors) node.recycle();
                anchors.clear();
            }
            SystemClock.sleep(50);
        }
    }

    @SuppressWarnings("deprecation")
    private String observe(JSONObject step) throws Exception {
        String action = step.getString("action"), value = step.getString("value");
        if (action.equals("measure")) return measure(step);
        String id = step.has("id") ? step.getString("id") : null;
        if (action.equals("snapshot") && id == null) return snapshot(null);
        long end = SystemClock.uptimeMillis() + 12000;
        ArrayList<AccessibilityNodeInfo> hits = new ArrayList<>();
        do {
            if (Build.VERSION.SDK_INT >= 33) ui.clearCache();
            try {
                collect(ui.getRootInActiveWindow(), action, value, id, hits, 0);
                count = hits.size();
                if (count > 1) return "AMBIGUOUS";
                if (count == 1) {
                    AccessibilityNodeInfo node = hits.get(0);
                    if (!node.refresh() || !app.equals(text(node.getPackageName())) ||
                        !matches(node, action, value, id)) {
                        count = 0;
                    } else {
                        switch (action) {
                            case "scroll":
                                AccessibilityNodeInfo.AccessibilityAction scroll;
                                switch (value) {
                                    case "down": scroll = AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_DOWN; break;
                                    case "up": scroll = AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_UP; break;
                                    case "left": scroll = AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_LEFT; break;
                                    case "right": scroll = AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_RIGHT; break;
                                    default: return "UNSUPPORTED";
                                }
                                if (!node.isScrollable()) return "UNSUPPORTED";
                                // AndroidX vertical lists may publish only the forward
                                // and backward accessibility actions.
                                if (!node.getActionList().contains(scroll) &&
                                        text(node.getClassName()).endsWith("RecyclerView")) {
                                    if (value.equals("down")) scroll = AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_FORWARD;
                                    if (value.equals("up")) scroll = AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_BACKWARD;
                                }
                                if (node.isEnabled() && node.getActionList().contains(scroll))
                                    return node.performAction(scroll.getId()) ? "OK" : "ACTION";
                                break;
                            case "snapshot":
                                Rect area = new Rect();
                                node.getBoundsInScreen(area);
                                return snapshot(area);
                            case "text": return "OK";
                            case "enabled": if (node.isEnabled()) return "OK"; break;
                            case "disabled": if (!node.isEnabled()) return "OK"; break;
                            case "value":
                                String current = node.isShowingHintText() ? "" : text(node.getText());
                                if (value.equals(current)) return "OK";
                                break;
                            case "focused": if (node.isFocused()) return "OK"; break;
                            case "press":
                                if (node.isEnabled() && node.isClickable())
                                    return node.performAction(AccessibilityNodeInfo.ACTION_CLICK) ? "OK" : "ACTION";
                                break;
                            case "submit":
                                if (!node.isFocused() || !node.isEnabled()) break;
                                if (Build.VERSION.SDK_INT < 30) return "UNSUPPORTED";
                                AccessibilityNodeInfo.AccessibilityAction enter = AccessibilityNodeInfo.AccessibilityAction.ACTION_IME_ENTER;
                                if (!node.getActionList().contains(enter)) return "UNSUPPORTED";
                                return node.performAction(enter.getId()) ? "OK" : "ACTION";
                            case "fill":
                                if (!node.isEnabled()) break;
                                if (value.contains("\n") && !node.isMultiLine()) return "UNSUPPORTED";
                                if (!node.isFocused() && !node.performAction(AccessibilityNodeInfo.ACTION_FOCUS))
                                    return "ACTION";
                                if (!node.refresh() || !node.isFocused() || !node.isEnabled() ||
                                    !app.equals(text(node.getPackageName())) || !matches(node, action, value, id))
                                    return "ACTION";
                                Bundle args = new Bundle();
                                args.putCharSequence(AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE, value);
                                return node.performAction(AccessibilityNodeInfo.ACTION_SET_TEXT, args) ? "OK" : "ACTION";
                            default: return "UNSUPPORTED";
                        }
                    }
                }
            } finally {
                for (AccessibilityNodeInfo node : hits) node.recycle();
                hits.clear();
            }
            SystemClock.sleep(50);
        } while (SystemClock.uptimeMillis() < end);
        return count == 0 ? "MISSING" : "STATE";
    }
}
