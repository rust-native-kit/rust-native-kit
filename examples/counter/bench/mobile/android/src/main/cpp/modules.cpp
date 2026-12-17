#include <DefaultTurboModuleManagerDelegate.h>
#include <FBReactNativeSpec.h>
#include <fbjni/fbjni.h>

// The comparison uses only the core package. No application TurboModules,
// generated app specs or third-party view managers to autolink.
extern "C" JNIEXPORT jint JNICALL JNI_OnLoad(JavaVM* vm, void*) {
    return facebook::jni::initialize(vm, [] {
        using namespace facebook::react;
        DefaultTurboModuleManagerDelegate::javaModuleProvider = &FBReactNativeSpec_ModuleProvider;
    });
}
