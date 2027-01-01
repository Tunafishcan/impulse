## 翻译几个界面标签
<!-- en: translate-a-few-labels b945b1cb -->

如果列表里没有你的语言，可以在电脑上基于现有语言做覆盖翻译。下面以在英文上试译芬兰语为例。

在 **设置 > 应用 > 语言** 中选择 **English**。点击 **导出**，再点击 **打开文件夹**。

![语言设为 English，高亮显示文件与重新加载按钮](images/language.webp)

用文本编辑器打开 `en.ftl`。找到下面两行，只修改 `=` 后面的文字：

```ftl
settings-app = Sovellus
language = Kieli
```

以 UTF-8 编码保存，然后点击 **重新加载**。**应用** 标签现在会显示为 **Sovellus**，**语言** 会显示为 **Kieli**。旁边的 **已覆盖** 徽章说明 Impulse 已加载该文件。

![重新加载后，Kieli 标签旁显示 已覆盖 徽章](images/translated.webp)

保持选中 **English**。这不会在语言列表里新增芬兰语。`en.ftl` 里可以只保留你改过的条目，缺失的内容会自动沿用内置文本。

想撤销修改，把 `en.ftl` 移出该文件夹，再点击 **重新加载** 即可。
