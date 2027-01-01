## Traduzir alguns textos
<!-- en: translate-a-few-labels b945b1cb -->

Se o seu idioma não está na lista, você pode traduzir por cima de um que já existe no seu PC. Veja como testar finlandês sobre o inglês.

Em **Configurações > App > Idioma**, selecione **English**. Clique em **Exportar** e depois em **Abrir pasta**.

![Idioma em English com os botões de arquivo e recarregar em destaque](images/language.webp)

Abra `en.ftl` em um editor de texto. Encontre estas duas linhas e altere só o texto depois de `=`:

```ftl
settings-app = Sovellus
language = Kieli
```

Salve em UTF-8 e clique em **Recarregar**. A aba **App** passa a mostrar **Sovellus**, e **Idioma** mostra **Kieli**. O selo **Substituído** confirma que o Impulse carregou o arquivo.

![Rótulo Kieli com o selo Substituído após recarregar](images/translated.webp)

Mantenha **English** selecionado. Isso não adiciona o finlandês à lista. Você pode deixar em `en.ftl` só as linhas traduzidas: o resto usa o texto integrado.

Para desfazer, tire `en.ftl` da pasta e clique em **Recarregar**.
