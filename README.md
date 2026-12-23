<img src="icone.png" width="96" alt="">

# NelonDeck

**Português** | [English](README.en.md) | [Español](README.es.md)

Tem um celular antigo parado na gaveta? O NelonDeck transforma ele em um painel do PC, pelo cabo USB: atalhos de jogos, monitor de desempenho, controle da live e chat da Twitch.

![Atalhos no tema CS2](capturas/cs2-atalhos.png)

## O que ele faz

- **Atalhos:** abre seus jogos da Steam e outros programas. Você troca cada um pelo próprio celular.
- **Monitor:** uso e clock da CPU, RAM, rede, disco e placa de vídeo AMD (uso, temperatura, clock, consumo e ventoinha).
- **Live:** troca de cena, inicia e para a live no OBS, e ajusta o volume do PC.
- **Chat da Twitch** em tela cheia, sem login.
- **Mudo rápido** do microfone e do som do Discord em todas as telas.
- **Três temas**, cada um com arte, letra e desenho próprios.
- **Três idiomas:** português, inglês e espanhol, escolhidos pelo idioma do aparelho.

| | Atalhos | Monitor | Live |
|---|---|---|---|
| **CS2** | ![](capturas/cs2-atalhos.png) | ![](capturas/cs2-monitor.png) | ![](capturas/cs2-live.png) |
| **PUBG** | ![](capturas/pubg-atalhos.png) | ![](capturas/pubg-monitor.png) | ![](capturas/pubg-live.png) |
| **ARK** | ![](capturas/ark-atalhos.png) | ![](capturas/ark-monitor.png) | ![](capturas/ark-live.png) |

Os números das imagens são de exemplo.

## Instalar em 2 passos

Você precisa de Windows 10 ou 11, um celular com Android 5 ou mais novo e um cabo USB que passe dados.

1. **No PC:** baixe o `NelonDeck.exe` em [Releases](../../releases/latest) e abra. A página de instalação aparece no navegador.
2. **No celular:** ligue a Depuração USB, conecte o cabo e clique em **Instalar no celular**. A página mostra onde fica essa opção em cada marca.

![Página de instalação](capturas/instalador.png)

Na mesma página você marca **Abrir junto com o Windows** e informa o seu canal da Twitch.

O Windows pode avisar que o arquivo é desconhecido, porque o programa não tem assinatura paga. O código está todo aqui, e o próprio GitHub compila cada versão a partir dele.

**Para usar a live:** no menu do topo do OBS, abra Ferramentas > Configurações do servidor WebSocket e marque **Ativar servidor WebSocket**.

## Como foi feito

| Parte | Feita em | Função |
|---|---|---|
| Programa do PC | Rust | Mede o PC, abre os jogos, fala com o OBS e a Twitch e entrega as telas |
| Telas | HTML, CSS e JavaScript puros | Leves o bastante para um celular de 2016 |
| App do celular | Java | Mostra as telas em tela cheia |

O celular e o PC conversam pelo cabo, com o `adb reverse`, da ferramenta oficial do Android. O painel só atende em `127.0.0.1:8787`: nada fica aberto na sua rede. Foi testado num Galaxy J5 Metal com Android 7.

## Privacidade e anti-cheat

- Não coleta nem envia dados. A internet só é usada para baixar a ferramenta do Google, uma vez, e para ler o chat da Twitch se você informar um canal.
- A senha do OBS é lida e usada só no seu PC.
- Não instala driver, não simula teclado ou mouse e não lê nem altera jogos. Por isso não mostra FPS nem temperatura da CPU. Mesmo assim, quem decide é o anti-cheat de cada jogo.

## Deu erro?

Clique no ícone perto do relógio, abra o **Registro de erros** e cole o texto em uma [Issue](../../issues). Ele não guarda senhas, canal nem nomes de jogos.

## Mudar do seu jeito

Instale o [Rust](https://rustup.rs) e abra o `Compilar.bat`.

- **Telas e temas:** `tela/index.html`
- **Textos e idiomas:** `tela/textos.js`
- **App Android:** `android/gerar.sh`

Ideias em aberto: dados de placas NVIDIA e Intel, chat do YouTube e novos temas. Contribuições são bem-vindas.

## Aviso sobre a bateria

Celular antigo ligado na energia o tempo todo pode estufar a bateria. Se a tampa ou a tela levantar, pare de usar.

## Licença e créditos

Criado por **Nelon**, com ajuda do Claude no código. Licença [MIT](LICENSE): pode usar, mudar e distribuir, mantendo o crédito.

Fontes Barlow, Teko, Stardos Stencil e Caesar Dressing sob a [SIL Open Font License](tela/fontes). Artes dos temas geradas por IA. Projeto de fã, sem ligação com Valve, Krafton, Studio Wildcard, Discord, Twitch ou OBS.
