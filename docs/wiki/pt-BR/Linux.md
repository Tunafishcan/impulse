<!-- en: top f85f7041 -->

Experimental. Use a Steam da sua distribuição, não o Flatpak. Abra a Steam uma vez. Instale `curl` e um destes: `unzip`, `python3` ou `bsdtar`.

## Instalar
<!-- en: install 4aefddac -->

```sh
curl -fsSL https://raw.githubusercontent.com/tweak-for-me/impulse/master/scripts/linux/impulse-proton | sh
```

## Manter suas configurações do Proton
<!-- en: keep-your-usual-proton-settings e175346c -->

**Requer o Impulse 0.16.0.** Se você já tinha instalado antes, rode o comando de instalação de novo.

Você não precisa da ferramenta de compatibilidade do Impulse nem de opções de inicialização. Abra o **Impulse** pelo menu de apps ou rode:

```sh
~/.local/bin/impulse-proton attach
```

- **Já está jogando?** Selecione o jogo no Impulse e clique em **Conectar**. O Impulse usa a mesma versão do Proton e o mesmo prefixo do último jogo iniciado.
- **Nenhum jogo aberto?** Escolha um jogo da Steam na biblioteca do Impulse e clique em **Jogar + trainer**. A Steam abre o jogo e o Impulse reabre no prefixo dele.

Se o jogo tiver launcher próprio, inicie primeiro pela Steam. Espere chegar ao menu principal antes de abrir o Impulse.

## Iniciar o Impulse automaticamente com um jogo
<!-- en: start-impulse-automatically-with-a-game e84280f1 -->

Reinicie a Steam. Clique com o botão direito no jogo e abra **Propriedades**. Escolha **uma** opção:

- **Geral > Opções de inicialização:** digite `~/.local/bin/impulse-proton %command%` para manter a versão do Proton escolhida.
- **Compatibilidade:** ative **Forçar o uso de uma ferramenta de compatibilidade do Steam Play específica** e escolha **Impulse**.

Inicie o jogo pela Steam. Siga os passos da [primeira abertura](First-launch.md). O Impulse fecha junto com o jogo.

<details>
<summary>Usar o Impulse em todos os jogos da Steam</summary>
<!-- en: use-impulse-for-all-steam-games c5259670 -->

Em **Steam > Configurações > Compatibilidade**, defina **Ferramenta de compatibilidade padrão** como **Impulse**. Em jogos com versão nativa para Linux, escolha uma ferramenta baseada em Proton nas opções de **Compatibilidade** do próprio jogo para rodar a versão Windows.

<img src="https://raw.githubusercontent.com/tweak-for-me/impulse/master/.github/media/linux-compat-tool.webp" alt="Configurações de Compatibilidade da Steam com o Impulse selecionado" width="560">

</details>

<details>
<summary>Caminhos de instalação e atualizações</summary>
<!-- en: installation-paths-and-updates ff660f48 -->

O instalador coloca o script em `~/.local/bin` e o Impulse em `~/.local/share/impulse`. O WebView2 pode levar alguns minutos para instalar na primeira abertura. O Impulse se atualiza sozinho. Rode o comando de instalação de novo para atualizar o script.

</details>

<details>
<summary>Solução de problemas</summary>
<!-- en: troubleshooting 6126846b -->

- **Nenhum jogo detectado:** confira se a Steam está rodando a versão Windows pelo Proton. Trainers que precisam abrir o jogo por conta própria não funcionam no Proton.
- **Versão específica do Proton:** com **Impulse** selecionado como ferramenta de compatibilidade, defina nas opções de inicialização do jogo `IMPULSE_PROTON="Proton 10.0" %command%`. Troque o nome se precisar.
- **Overlay indisponível:** o Proton aceita só [No jogo](Overlay.md). Use o [painel remoto](Remote-panel.md) no celular ou no navegador da Steam (**Shift+Tab**).
- **Barras de cores em vez de vídeo:** rode `steam steam://unlockh264/`, reinicie a Steam e abra o jogo de novo.
- **NTFS:** a ferramenta da Steam pode mover um prefixo novo para `~/.local/share/impulse/compatdata`. Para exFAT, mova o jogo para um disco Linux.

</details>
