<!-- english: 66a9e9a6812d -->
# Android 绑定

从 Rust 调用 Android SDK、AndroidX 和 Material。

`platforms/android/rnkit-android-sdk` 由 `tools/rnkit-codegen` 根据 `android.jar` 生成。它以 API 37.0 和 API 36 合并后的内容为基准，绑定了 99,559 个声明中的 99,485 个。其余 74 个是 final 类的 protected 成员，没有任何类可以访问。[`api.tsv`](../../platforms/android/rnkit-android-sdk/api.tsv) 列出了每个声明的 Rust 名称或没有名称的原因，并为以后的 SDK 版本固定这些名称。表中还标出了只有子类才能访问的 2,319 个声明：protected 成员和抽象类的构造函数。

`since` 列可以与 `rnkit_android_sdk::with_api(env, 30, || manager.get_current_window_metrics())` 配合使用。它在进入闭包之前检查 `SDK_INT`，在较旧的设备上返回 `UnsupportedApi { required, actual }`。类的查找和构造请放在闭包内部。权限检查、可选功能和 SDK 扩展需要另外处理。直接调用 SDK 时，仍会假定成员存在。

启用 `android-os` feature 后，`api_version(env)` 会读取一次 SDK 的主版本和次版本。36 以下返回主版本和零。对于 36.1 新增的 API，使用 `with_api_range(env, (36, 1).., || ...)`。如果 SDK 记录了 API 的移除，表中的 `removed` 列给出不包含在内的上限。例如，旧的 FingerprintManager 绑定保留用于 `(23, 0)..(37, 0)`。表中记录的是两个 JAR 的声明，设备可能只支持其中一部分。

在 Android 控件的工厂或配置闭包中安装的本地接口监听器，归那个视图所有。移除控件或断开 Activity 时，监听器就会失效，之后按返回类型返回 Java 的默认值。共享的代理、这些闭包之外的工作和逻辑上的界面各有自己的生命周期。`Subclass::state` 现在返回一个守卫，解引用后得到值。比较身份时，请借用 `&*guard`。JNI 参数的实现必须遵守不安全的 `Arg` 约定。临时的局部引用不能离开它的 JNI 帧。


- 每个包含函数的 Java 包对应一个 Cargo feature，共 297 个，没有超过 crates.io 允许的 300 个。类型始终会编译，成员随 feature 编译。`android.telephony.ims.stub`、`dalvik.annotation.optimization` 和 `javax.xml` 这三个包只有常量，没有 feature，常量始终会编译。
- 引用就是 JNI 句柄：`&TextView` 没有包装，也没有引用计数。如果要在当前原生调用结束后继续保留，使用 `global()`。
- 标有 `@NonNull` 的返回值是 `&T`，其他是 `Option<&T>`。声明的异常变成 `Result`，其他异常会展开到边界，并在 Java 中再次抛出。`catch` 可以提前截住它。
- 1,099 个接口都有 `_Impl` trait，以及 `implement` 和 `implement_local`。其中 477 个只有一个抽象方法的接口，还可以通过 `from_fn` 和 `from_fn_local` 接收闭包。调用由一个内嵌的小类和 `java.lang.reflect.Proxy` 传递，所以应用不需要编写 Java。
- 启用 `extend` feature 后，Rust 可以扩展全部 2,114 个不是 final 且有构造函数的类。应用请求时，绑定会写出这个类，在 Android 上是 dex 文件，在桌面 VM 上是 class 文件，再由 Java 从内存加载。这同样不需要应用编写 Java。

%%code 1%%

- 每个可以被子类重写的方法，在 `class` 中都有一个对应的函数，共 20,521 个，写在最先声明该方法的类上。函数体接收 Rust 值、对象和参数。`this.above()` 相当于 Java 的 `super`，`this.protected()` 提供 protected 成员。父类的构造函数保留原名，并多接收一个 Rust 值作为参数。
- 函数体不能捕获任何变量，因为 Java 调用的是普通函数。它需要的内容都放在 Rust 值里。捕获了变量就无法通过构建。
- Java 回收对象之后，会丢弃 Rust 值。`extend` 接收所有线程都能使用的值，`extend_local` 则把值留在创建对象的线程上。
- 如果某个方法在中间的类里已经是 final，就不能为它提供函数体。这会是类型错误，而不是到了设备上才出错。
- 新的类可以实现父类没有的接口。`class.implement::<Checkable>()` 提供 `android.widget.Checkable` 各方法对应的函数。这样，列表就可以勾选由 Rust 编写的行，由 Rust 编写的适配器也可以是 `Filterable`。
- 定义类时，如果有方法没有函数体，会被拒绝，并指出方法的名称：可能是父类的抽象方法，也可能是新增接口中没有默认实现的方法。生成器从公开 API 得出这些方法，父类是否已经实现了它们，则由设备判断。

%%code 2%%

Activity、service、receiver 和 provider 这些 manifest 组件，由 Android 按名称自行创建。但 Rust 在应用运行时写出的类，没有 Android 能直接加载的名称，所以需要一个中间人：manifest 把这个仓库中唯一的 Java 类指定为组件工厂，由它加载 Rust 库，并先向 Rust 查询。

%%code 3%%

%%code 4%%

- `rust_native::android::activity` 是工具包界面所用的 Activity。Android 替换 Activity 时，例如旋转之后，它会保留界面的状态。
- [`Components.java`](../../platforms/android/rnkit-android-sdk/java/dev/rnkit/Components.java) 对所有应用都一样。把它所在的文件夹加入宿主的 Java 源码。Rust 没有列出的名称仍是应用自己的类，所以 Kotlin 和 Rust 组件可以写在同一个 manifest 中。
- Android 从 API 28 开始有这个工厂。在 API 26 和 27 上，只由 Rust 提供的名称无法启动。
- 布局文件中指定的视图和 `Application` 对象，仍由应用自己的类创建。

%%code 5%%

第三条命令在构建机器的 Java VM 上，以 `-Xcheck:jni` 运行 `java.*` 绑定，其中包括由 Rust 扩展的类和 `components!` 宏。没有 JDK 时，测试会说明这一点并通过。最后一条命令重新生成 crate，并与仓库中的比较。两次生成的字节完全相同，即使没有之前的表，名称也一样。

## AndroidX 和 Material

可选的 [rnkit-android-libraries](../../platforms/android/rnkit-android-libraries) crate 使用与平台相同的 JNI 句柄。请启用所调用的包对应的 Cargo feature，例如 `androidx-core-graphics` 或 `com-google-android-material-color`。Android 宿主中必须有对应的 AAR。调试版计数器使用 `androidx.core:core:1.18.0` 和 `com.google.android.material:material:1.13.0`，比较生成的 Rust 调用与 Kotlin 调用。它的调试 manifest 选用了 RNKit 组件工厂。两个 APK 都包含 AndroidX RecyclerView 1.3.2，用于历史记录示例。可选的 Material 绑定检查只在调试版 APK 中运行。

生成器读取每个内嵌的 `classes.jar`，检查其中的构件版本，去掉合成的和受限制的所属类，遍历外层类，并记录 `@RequiresApi` 级别。固定的可见性规则还会排除这两个版本中隐藏的 Java 声明和 Kotlin 内部入口。升级任一依赖之前，请用新的源码包检查这些规则。[LibraryVisibility.java](../../tools/rnkit-codegen/scripts/LibraryVisibility.java) 不运行库，就能列出标有 `@hide` 的 Java 声明。

[库的表](../../platforms/android/rnkit-android-libraries/api.tsv)包含 615 个类型（Core 341 个，Material 274 个）、7,129 个可调用或仅供子类使用的成员、107 个接口实现，以及 198 个可以由 Rust 派生子类的类。83 个包 feature 可以单独启用。`androidx-core` 或 `material` 启用整组，`extend` 加上所属的包则用来重写方法。独立的 JNI 宿主需要在第一个回调之前调用 `activity.register_class_loader()`。工具包的 Activity 会自动安装它的加载器。

- 如果具体类的基类只有部分信息，就只提供这个类自己声明的可重写方法。标有 `declared` 的 55 行采用这条规则。约定不完整的抽象基类，以及涉及隐藏类的签名，仍然不可用，原因写在每个未解析的行中。final 类和没有可调用构造函数的类，不能通过这个 API 派生子类。
- [解析后的依赖层次](../../tools/rnkit-codegen/src/android/libraries/references.tsv)提供 62 个引用类型，保留 MaterialButton 到 Button 再到 View 这样的转换，但不增加第三方的方法绑定。
- 调试版 Android 宿主会把 [ABI 清单](../../platforms/android/rnkit-android-libraries/abi.tsv)与 APK 中的类进行比较。在 API 36 手机模拟器和 36.1 平板模拟器上，测试解析了全部 7,129 个成员描述符，并检查了 829 个可赋值关系。另外的执行测试涵盖文字方向、颜色、带 Rust 重写的 Material 按钮、经过类型擦除并带有检查转换的滑块回调，以及调用父类的 AndroidX 对象池。发布版 APK 中没有这份清单。
- 更新宿主依赖时，请根据实际的 Gradle 运行时类路径重新生成引用快照。替换仓库中的文件之前，请检查差异。类路径文件包含本机路径，位于 `target` 下。

%%code 6%%

%%code 7%%

## 在其他应用中显示界面

`rust_native::android::open(root, 0, view)` 把工具包的界面放进其他应用的 `FrameLayout`，例如用 Expo 或 Kotlin 编写的应用。它返回一个键。把返回键操作传给 `system_back(env, key)`，它会告诉你界面内部是否有可以返回的内容。视图消失时，调用 `close(env, key)`。

工具包加入自己应用的 Kotlin 文件也要复制过去。选择文件和请求权限时，需要从 Activity 得到结果，而这里的 Activity 属于另一个应用。工具包会添加一个没有视图的 fragment `dev.rnkit.RnkitResults`，在那里接收结果，所以 Activity 不需要写任何代码。

包可以用 `rust_native::android::with_context(|context| ...)` 读取系统的内容。在第一个界面打开之前，以及在 UI 线程之外的任何线程上，它都返回 `None`。

## 原生依赖和存储

`rnkit check` 和 `rnkit build` 会为每个 Android ABI 配置所选 NDK 中对应的 C 编译器、C++ 编译器、归档工具和 ranlib。`rnkit dev` 期间的原生构建也使用同样的设置。你明确指定的工具会保留。在 CLI 之外直接运行 `cargo check` 时，使用你自己提供的环境。参见 [Android NDK 关于其他构建系统的指南](https://developer.android.com/ndk/guides/other_build_systems)。

Android 宿主会提供应用的 context，并自动打包 `RnkitSecrets.kt` 扩展。请从共享的 Rust 源码使用[设备存储](../guide/device.md#native-storage)。

对于带有旧数据库密钥的现有安装，只有当旧应用使用 Android Keystore AES-GCM、128 位标签，并且把 Base64 编码的密文和 IV 分别保存在 SharedPreferences 中时，才启用迁移。

%%code 8%%

只有现有数据库在新存储中没有密钥时，`store.database_key(slot, true)` 才会导入旧值。旧密钥缺失或无法读取时，返回错误。原来的偏好设置保持不变。新数据库、普通的 `get` 和 `set` 调用，以及其他操作系统都会忽略这个选项。
