package dev.rnkit;

import android.app.Activity;
import android.app.AppComponentFactory;
import android.app.Application;
import android.app.Service;
import android.content.BroadcastReceiver;
import android.content.ContentProvider;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.os.Bundle;
import android.util.Log;

/**
 * Lets Rust make the components that the manifest names: activities, services, receivers and
 * providers. Android asks this class for each of them, from API level 28 on. The class loads the
 * Rust library of the application and asks Rust first. A name that Rust does not answer is a
 * class of the application, as without this class.
 *
 * <pre>
 * &lt;application android:appComponentFactory="dev.rnkit.Components"&gt;
 *     &lt;meta-data android:name="dev.rnkit.library" android:value="app" /&gt;
 *     &lt;activity android:name="app.Main" android:exported="true"&gt; ...
 * </pre>
 *
 * No class `app.Main` exists. `libapp.so` answers the name with an object of a class that Rust
 * wrote below `android.app.Activity`. This file is the only Java that such an application has,
 * and it is the same for every application. In Rust, `rnkit_android_sdk::components!` lists the
 * names.
 *
 * Android calls every method here on the main thread of the process.
 */
public final class Components extends AppComponentFactory {
    private Application application;
    private boolean asked;
    private boolean loaded;

    @Override
    public Application instantiateApplication(ClassLoader loader, String name)
            throws InstantiationException, IllegalAccessException, ClassNotFoundException {
        application = super.instantiateApplication(loader, name);
        return application;
    }

    @Override
    public Activity instantiateActivity(ClassLoader loader, String name, Intent intent)
            throws InstantiationException, IllegalAccessException, ClassNotFoundException {
        Object made = make(name);
        return made != null ? (Activity) made : super.instantiateActivity(loader, name, intent);
    }

    @Override
    public Service instantiateService(ClassLoader loader, String name, Intent intent)
            throws InstantiationException, IllegalAccessException, ClassNotFoundException {
        Object made = make(name);
        return made != null ? (Service) made : super.instantiateService(loader, name, intent);
    }

    @Override
    public BroadcastReceiver instantiateReceiver(ClassLoader loader, String name, Intent intent)
            throws InstantiationException, IllegalAccessException, ClassNotFoundException {
        Object made = make(name);
        return made != null ? (BroadcastReceiver) made : super.instantiateReceiver(loader, name, intent);
    }

    @Override
    public ContentProvider instantiateProvider(ClassLoader loader, String name)
            throws InstantiationException, IllegalAccessException, ClassNotFoundException {
        Object made = make(name);
        return made != null ? (ContentProvider) made : super.instantiateProvider(loader, name);
    }

    /** The object that Rust makes for a name of the manifest, or null. */
    private Object make(String name) {
        if (!asked) {
            // Android has attached the application by now, so the manifest can be read.
            asked = true;
            String library = library();
            if (library != null) {
                System.loadLibrary(library);
                loaded = true;
            } else {
                Log.w("rnkit", "The manifest has no meta-data dev.rnkit.library. Rust makes no component.");
            }
        }
        return loaded ? create(name) : null;
    }

    /** The value of `dev.rnkit.library` in the manifest: the Rust library without `lib` and `.so`. */
    private String library() {
        if (application == null) {
            return null;
        }
        try {
            Bundle data = application
                    .getPackageManager()
                    .getApplicationInfo(application.getPackageName(), PackageManager.GET_META_DATA)
                    .metaData;
            return data == null ? null : data.getString("dev.rnkit.library");
        } catch (PackageManager.NameNotFoundException gone) {
            return null;
        }
    }

    private static native Object create(String name);
}
