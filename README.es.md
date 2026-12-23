<img src="icone.png" width="96" alt="">

# NelonDeck

[Português](README.md) | [English](README.en.md) | **Español**

¿Tienes un móvil antiguo guardado en un cajón? NelonDeck lo convierte en un panel del PC por el cable USB: accesos a juegos, monitor de rendimiento, control del directo y chat de Twitch.

![Accesos en el tema CS2](capturas/cs2-atalhos.png)

## Qué hace

- **Accesos:** abre tus juegos de Steam y otros programas. Cambias cada uno desde el móvil.
- **Monitor:** uso y reloj de la CPU, RAM, red, disco y tarjeta gráfica AMD (uso, temperatura, reloj, consumo y ventilador).
- **Directo:** cambia de escena, inicia y detiene el directo en OBS, y ajusta el volumen del PC.
- **Chat de Twitch** a pantalla completa, sin iniciar sesión.
- **Silencio rápido** del micrófono y del sonido de Discord en todas las pantallas.
- **Tres temas**, cada uno con su arte, letra y diseño.
- **Tres idiomas:** portugués, inglés y español, según el idioma del dispositivo.

| | Accesos | Monitor | Directo |
|---|---|---|---|
| **CS2** | ![](capturas/cs2-atalhos.png) | ![](capturas/cs2-monitor.png) | ![](capturas/cs2-live.png) |
| **PUBG** | ![](capturas/pubg-atalhos.png) | ![](capturas/pubg-monitor.png) | ![](capturas/pubg-live.png) |
| **ARK** | ![](capturas/ark-atalhos.png) | ![](capturas/ark-monitor.png) | ![](capturas/ark-live.png) |

Los números de las imágenes son de ejemplo.

## Instalar en 2 pasos

Necesitas Windows 10 u 11, un móvil con Android 5 o más nuevo y un cable USB que transmita datos.

1. **En el PC:** descarga `NelonDeck.exe` desde [Releases](../../releases/latest) y ábrelo. La página de instalación aparece en el navegador.
2. **En el móvil:** activa la depuración USB, conecta el cable y haz clic en **Instalar en el móvil**. La página muestra dónde está esa opción en cada marca.

En la misma página puedes marcar **Abrir al iniciar Windows** e indicar tu canal de Twitch.

Windows puede avisar de que el archivo es desconocido, porque el programa no tiene firma de pago. Todo el código está aquí, y el propio GitHub compila cada versión.

**Para el directo:** en el menú superior de OBS, abre Herramientas > Ajustes del servidor WebSocket y marca **Habilitar servidor WebSocket**.

## Cómo se hizo

El programa del PC está en Rust, las pantallas en HTML, CSS y JavaScript puros, y la app en Java. El móvil y el PC hablan por el cable con `adb reverse`, de la herramienta oficial de Android. El panel solo responde en `127.0.0.1:8787`: nada queda abierto en tu red.

## Privacidad y anti-cheat

- No recopila ni envía datos. Solo usa internet para descargar la herramienta de Google, una vez, y para leer el chat de Twitch si indicas un canal.
- La contraseña de OBS se lee y se usa solo en tu PC.
- No instala drivers, no simula teclado ni ratón y no lee ni modifica juegos. Por eso no muestra FPS ni temperatura de la CPU. Aun así, decide el anti-cheat de cada juego.

## ¿Algo falló?

Haz clic en el icono junto al reloj, abre el **Registro de errores** y pega el texto en una [Issue](../../issues).

## Batería

Un móvil antiguo siempre enchufado puede hinchar la batería. Si la tapa o la pantalla se levantan, deja de usarlo.

## Licencia y créditos

Creado por **Nelon**, con ayuda de Claude en el código. Licencia [MIT](LICENSE): úsalo, cámbialo y compártelo, manteniendo el crédito.

Fuentes bajo la [SIL Open Font License](tela/fontes). Arte de los temas generado por IA. Proyecto de fans, sin relación con Valve, Krafton, Studio Wildcard, Discord, Twitch u OBS.
