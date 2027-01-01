## Traduce algunas etiquetas
<!-- en: translate-a-few-labels b945b1cb -->

Si tu idioma no está en la lista, puedes traducir uno existente en tu PC. Por ejemplo, así puedes probar el finlandés sobre el inglés.

En **Ajustes > App > Idioma**, selecciona **English**. Pulsa **Exportar** y luego **Abrir carpeta**.

![Idioma en English con los botones de archivo y recarga resaltados](images/language.webp)

Abre `en.ftl` en un editor de texto. Busca estas dos entradas y cambia solo el texto después de `=`:

```ftl
settings-app = Sovellus
language = Kieli
```

Guárdalo como UTF-8 y pulsa **Recargar**. La pestaña **App** ahora dice **Sovellus** e **Idioma** dice **Kieli**. La etiqueta **Sobrescrito** confirma que Impulse cargó el archivo.

![Texto Kieli con la etiqueta Sobrescrito tras recargar](images/translated.webp)

Deja seleccionado **English**. Esto no añade finlandés a la lista. Puedes dejar solo tus entradas traducidas en `en.ftl`; las que falten usarán el texto integrado.

Para deshacer los cambios, saca `en.ftl` de la carpeta y pulsa **Recargar**.
