<!-- english: 62cf0fdf916c -->
# 多语言

让应用以用户的语言显示。先在 `Cargo.toml` 中启用这个 feature：

%%code 1%%

在 `locales` 中为每种语言放一个文件：

%%code 2%%

%%code 3%%

每个条目都会变成一个函数：

%%code 4%%

- 在界面中调用 `words()`，在闭包中调用各个条目，文字就会随语言改变。
- 条目不存在或缺少参数时，无法编译。如果某个语言文件中有基准语言没有的条目，或花括号中有基准语言没有的名称，也无法编译。
- 缺少的文字用基准语言代替。基准语言默认是 `en`，也可以自己指定：`translations!("locales", base = "ko")`。
- 带有 `other` 的表表示复数。可用的形式有 `zero`、`one`、`two`、`few`、`many` 和 `other`，由 `count` 按该语言的规则选择。
- 参数按字母顺序排列，跟在 `count` 之后。要显示花括号，写 <span v-pre>`{{`</span> 和 <span v-pre>`}}`</span>。
- `pt-BR` 依次使用 `pt-BR.toml`、`pt.toml`、葡萄牙语的其他地区，最后是基准语言。

## 让用户选择

%%code 5%%

应用会记住用户的选择。已经打开的第二个窗口会在下次启动时采用它。

在 `Cargo.toml` 中写了 `languages` 之后，iOS 和 Android 13 及以上版本的系统设置中可以为这个应用单独选择语言，应用会自动跟随。
