## Jogos e trainers
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Meu jogo sumiu da biblioteca</summary>
<!-- en: my-game-is-missing-from-the-library d5416803 -->

[Confira os filtros da biblioteca](Games-and-trainers.md#find-a-missing-game) e, se precisar, use **+ Jogo** para escolher o `.exe` do jogo.

</details>

<details>
<summary>O Impulse diz “Aguardando o jogo”, mas ele já está aberto</summary>
<!-- en: impulse-says-waiting-for-the-game-but-its-already-running ba1dc0b8 -->

Confira se o jogo, a loja e a edição selecionados batem com o que você abriu. Se você abriu um launcher ou gerenciador de mods, espere o menu principal do jogo. Se aparecer **Escolher processo**, selecione o próprio jogo.

</details>

<details>
<summary>Um mod parou de fazer efeito depois que o jogo atualizou</summary>
<!-- en: a-mod-has-no-effect-after-a-game-update 38325ad0 -->

Confira a [versão do trainer](Games-and-trainers.md#pick-a-wand-trainer). Reinicie o jogo e teste só esse mod. Depois teste o mesmo trainer no Wand ou a mesma tabela no Cheat Engine com o Impulse fechado. Se falhar lá também, fale com o autor do trainer ou da tabela.

</details>

<details>
<summary>O jogo fecha sozinho, perde o som ou trava</summary>
<!-- en: the-game-crashes-loses-sound-or-stops-responding 938ce610 -->

Tente [iniciar sem mods](Games-and-trainers.md#start-the-game-first), com o [overlay desligado](Overlay.md#turn-off-the-overlay) e sem outros mods. Se o trainer permitir conectar depois, espere chegar ao menu principal antes de clicar em **Conectar**.

</details>

<details>
<summary>Os atalhos não funcionam</summary>
<!-- en: hotkeys-do-nothing c0c52164 -->

Para mods, confira se o trainer está rodando. Abra **Configurações > Atalhos** e veja se os atalhos estão ativos. Se **Onde usar** estiver em **No jogo**, o jogo precisa estar em primeiro plano. [Troque o atalho](Hotkeys-and-collections.md) se dois mods usarem a mesma tecla.

</details>

<details>
<summary>O overlay não aparece</summary>
<!-- en: the-overlay-doesnt-show c5d5e551 -->

Confira **Configurações > Overlay > Modo** e **⋯ > Modo do overlay** do jogo. Se nenhum estiver em **Off**, teste o modo janela sem borda ou [mude o modo do overlay](Overlay.md#which-mode-should-i-use).

[O overlay abre, mas os marcadores do mapa não aparecem](Pins-in-the-game.md#when-something-is-off)

</details>

<details>
<summary>O jogo para de salvar depois que eu conecto</summary>
<!-- en: the-game-stops-saving-after-i-attach c0a3beed -->

Veja no histórico da proteção contra ransomware do seu antivírus se algum save foi bloqueado. Anote o arquivo e o app indicados. Não desative a proteção nem coloque toda a pasta de jogos nas exceções.

</details>

<details>
<summary>Salvar está ativo, mas o valor continua voltando</summary>
<!-- en: save-is-on-but-a-value-keeps-resetting 58b4b6d9 -->

Confira [Salvos](Hotkeys-and-collections.md#restore-mods-next-time) antes de iniciar. Alguns trainers não deixam o Impulse restaurar determinados mods. Para um slider, tente uma [tecla de valor](Hotkeys-and-collections.md#switch-between-two-values).

</details>

## Login e atualizações
<!-- en: sign-in-and-updates d1f6b0db -->

<details>
<summary>O Impulse entrou na conta errada do Wand</summary>
<!-- en: impulse-picked-up-the-wrong-wand-account 2fb876c3 -->

Se sua build tiver uma aba **Wand** em **Configurações > Fontes**, clique em **Sair** lá e depois em **Entrar** com a conta certa. O app do Wand continua conectado.

</details>

<details>
<summary>Uso o Google no Wand e não tenho senha</summary>
<!-- en: i-used-google-for-wand-and-have-no-password b002dc69 -->

Escolha **Esqueceu a senha?** na tela de login do Wand para criar uma senha do Wand. Não digite sua senha do Google.

</details>

<details>
<summary>A verificação de segurança ou o download de um componente falha</summary>
<!-- en: the-security-check-or-a-component-download-fails bae7ffe5 -->

Se o Impulse avisar que falta o **WebView2 Runtime**, instale e abra o Impulse de novo. Em erro de download, confira sua conexão e **Configurações > App > Proxy**. Se o erro continuar, inclua a mensagem exata e o log no seu relato.

</details>

<details>
<summary>A atualização baixou, mas a versão não mudou</summary>
<!-- en: an-update-downloaded-but-the-version-hasnt-changed a6eb8441 -->

As atualizações são instaladas quando o Impulse fecha. Se fechar a janela só esconde o app na bandeja, clique com o botão direito no ícone e escolha **Sair**, depois abra o Impulse de novo.

</details>

## Conexão do celular
<!-- en: phone-connection 78501caf -->

- Use a mesma rede confiável. O Wi-Fi de visitantes pode isolar os dispositivos.
- Em **Painel remoto > Rede**, selecione o endereço que seu celular consegue acessar. Para Tailscale, escolha o endereço dele.
- Se o Firewall do Windows bloquear a conexão, use **Liberar no firewall** só em uma rede privada confiável.
- [Escaneie um novo QR Code](Remote-panel.md). Cada código vale uma vez e muda a cada cinco minutos.

## Verificar seu download
<!-- en: verify-your-download d663faa2 -->

Baixe o `Impulse.zip` da [release oficial](https://github.com/tweak-for-me/impulse/releases/latest). O GitHub Actions gera o arquivo. Em uma [release imutável](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/immutable-releases), a tag e os arquivos não podem ser trocados depois da publicação.

Com o [GitHub CLI](https://cli.github.com/) instalado, rode este comando na pasta onde está o arquivo mais recente:

```sh
gh release verify-asset Impulse.zip -R tweak-for-me/impulse
```

Uma correspondência confirma que você tem o arquivo publicado. Isso não prova que o arquivo é seguro nem verifica trainers baixados à parte. Se ficar em dúvida sobre um alerta do antivírus, deixe o arquivo em quarentena e peça uma análise ao fabricante do antivírus.

## Reportar um bug
<!-- en: report-a-bug 13fee4da -->

Confira se está na [última release](https://github.com/tweak-for-me/impulse/releases/latest). Abra **Log > Pasta** na barra de status e anexe o `impulse.log` completo no seu [relato de bug](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml). Informe a versão do jogo, a loja, como você iniciou, outras ferramentas em uso e os passos para reproduzir o problema.

Revise os anexos para tirar dados pessoais. Nunca publique senhas, tokens ou códigos de pareamento. [Reporte falhas de segurança em privado](https://github.com/tweak-for-me/impulse/security/policy).
