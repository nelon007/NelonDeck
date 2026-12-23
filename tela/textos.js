// Traduções do painel. A chave é o texto em português; idioma sem tradução cai no inglês.
// Para acrescentar um idioma, copie o bloco "en" e troque a sigla.
var IDIOMAS = {
  en: {
    'Microfone': 'Mic', 'Placa de vídeo': 'Graphics card', 'Ponto quente': 'Hot spot', 'Consumo': 'Power', 'Ventoinha': 'Fan',
    'Baixando': 'Download', 'Enviando': 'Upload', 'Disco livre': 'Free disk', 'Uso da placa': 'GPU usage', 'Temperatura': 'Temperature',
    'Placa': 'GPU', 'Clock placa': 'GPU clock', 'Clock CPU': 'CPU clock', 'Anterior': 'Previous', 'Cancelar': 'Cancel', 'Próxima': 'Next',
    'Atalhos da tela inicial. Toque em um para trocar.': 'Home screen shortcuts. Tap one to change it.', 'Esperando o PC': 'Waiting for the PC',
    'Não funcionou': 'Didn’t work', 'Sem microfone': 'No microphone', 'Discord sem som': 'Discord has no sound', 'Abrindo': 'Opening', 'Parando': 'Stopping', 'Iniciando': 'Starting',
    'Ao vivo': 'Live', 'Confirmar?': 'Confirm?', 'Parar live': 'Stop stream', 'Iniciar live': 'Start stream',
    'Lendo a Steam': 'Reading Steam', 'O que entra no lugar deste?': 'What should replace this one?', 'Trocado': 'Changed', 'de': 'of', 'Internet': 'Browser',
    'O OBS está aberto, mas a conexão está desligada nele. No PC: Ferramentas > Configurações do servidor WebSocket > marque Ativar servidor WebSocket > OK. É só uma vez.': 'OBS is open, but its connection is off. On the PC: Tools > WebSocket Server Settings > check Enable WebSocket server > OK. You only do this once.',
    'O OBS recusou a senha. Feche e abra o OBS e tente de novo.': 'OBS refused the password. Close and reopen OBS, then try again.', 'OBS fechado. Toque aqui para abrir.': 'OBS is closed. Tap here to open it.',
    'Falta dizer qual é o seu canal da Twitch. No PC, clique no ícone do NelonDeck perto do relógio e abra Instalar no celular e ajuda.': 'Tell NelonDeck your Twitch channel. On the PC, click its icon near the clock and open Install on phone and help.',
    'Chat conectado. As mensagens aparecem aqui.': 'Chat connected. Messages show up here.', 'Conectando ao chat.': 'Connecting to chat.',
    'Voltar aos controles': 'Back to controls', 'Configurações': 'Settings',
    // página de instalação
    'Abrir junto com o Windows': 'Open when Windows starts', 'Aguarde': 'Please wait', 'Baixar do Google': 'Download from Google', 'Atualizar o app': 'Update the app', 'Instalar no celular': 'Install on phone', 'Procurando.': 'Searching.',
    'Falta a ferramenta do Google que conversa com o celular (cerca de 8 MB).': 'Google’s tool for talking to the phone is missing (about 8 MB).', 'Nenhum celular no cabo.': 'No phone on the cable.',
    'Mais de um celular conectado. Deixe só um para instalar.': 'More than one phone connected. Leave only one to install.',
    'Celular encontrado. Aceite o aviso "Permitir depuração USB" na tela dele e marque "Sempre permitir".': 'Phone found. Accept "Allow USB debugging" on its screen and check "Always allow".',
    'Celular encontrado, mas sem resposta. Reconecte o cabo.': 'Phone found, but not responding. Reconnect the cable.', 'conectado, com o NelonDeck instalado.': 'connected, NelonDeck installed.', 'conectado.': 'connected.',
    'O NelonDeck foi fechado. Abra de novo no PC.': 'NelonDeck was closed. Open it again on the PC.', 'Canal salvo. Abra o Chat no celular.': 'Channel saved. Open Chat on the phone.', 'Canal removido.': 'Channel removed.',
    'Esse nome de canal não existe na Twitch. Use só letras, números e _.': 'That can’t be a Twitch channel name. Use only letters, numbers and _.',
    'Instalando no celular. Olhe a tela dele, pode pedir confirmação.': 'Installing on the phone. Check its screen, it may ask you to confirm.', 'Baixando a ferramenta do Google.': 'Downloading Google’s tool.',
    'Ferramenta pronta. Conecte o celular e aceite o aviso na tela dele.': 'Tool ready. Connect the phone and accept the prompt on its screen.', 'Pronto! O NelonDeck está aberto no celular.': 'Done! NelonDeck is open on the phone.',
    'Não consegui baixar a ferramenta do Google. Confira a internet e tente de novo.': 'Couldn’t download Google’s tool. Check your internet and try again.',
    'Nenhum celular no cabo. Confira a Depuração USB e se o cabo passa dados.': 'No phone on the cable. Check USB debugging and that the cable carries data.', 'Deixe só um celular conectado para instalar.': 'Leave only one phone connected to install.',
    'O celular bloqueou. Nas Opções do desenvolvedor, ligue também "Instalar via USB" (comum em Xiaomi).': 'The phone blocked it. In Developer options, also turn on "Install via USB" (common on Xiaomi).',
    'Já existe outra versão do app no celular. Desinstale e tente de novo.': 'Another version of the app is on the phone. Uninstall it and try again.', 'O celular está sem espaço livre.': 'The phone is out of space.', 'O celular recusou a instalação.': 'The phone refused the installation.'
  },
  es: {
    'Microfone': 'Micrófono', 'Placa de vídeo': 'Tarjeta gráfica', 'Ponto quente': 'Punto caliente', 'Consumo': 'Consumo', 'Ventoinha': 'Ventilador',
    'Baixando': 'Descarga', 'Enviando': 'Subida', 'Disco livre': 'Disco libre', 'Uso da placa': 'Uso de GPU', 'Temperatura': 'Temperatura',
    'Placa': 'GPU', 'Clock placa': 'Reloj GPU', 'Clock CPU': 'Reloj CPU', 'Anterior': 'Anterior', 'Cancelar': 'Cancelar', 'Próxima': 'Siguiente', 'Volume': 'Volumen', 'Clock': 'Reloj',
    'Atalhos da tela inicial. Toque em um para trocar.': 'Accesos de la pantalla inicial. Toca uno para cambiarlo.', 'Esperando o PC': 'Esperando al PC',
    'Não funcionou': 'No funcionó', 'Sem microfone': 'Sin micrófono', 'Discord sem som': 'Discord sin sonido', 'Abrindo': 'Abriendo', 'Parando': 'Deteniendo', 'Iniciando': 'Iniciando',
    'Ao vivo': 'En directo', 'Confirmar?': '¿Confirmar?', 'Parar live': 'Parar directo', 'Iniciar live': 'Iniciar directo',
    'Lendo a Steam': 'Leyendo Steam', 'O que entra no lugar deste?': '¿Qué va en su lugar?', 'Trocado': 'Cambiado', 'de': 'de', 'Internet': 'Internet',
    'O OBS está aberto, mas a conexão está desligada nele. No PC: Ferramentas > Configurações do servidor WebSocket > marque Ativar servidor WebSocket > OK. É só uma vez.': 'OBS está abierto, pero su conexión está apagada. En el PC: Herramientas > Ajustes del servidor WebSocket > marca Habilitar servidor WebSocket > Aceptar. Solo una vez.',
    'O OBS recusou a senha. Feche e abra o OBS e tente de novo.': 'OBS rechazó la contraseña. Cierra y abre OBS e inténtalo de nuevo.', 'OBS fechado. Toque aqui para abrir.': 'OBS está cerrado. Toca aquí para abrirlo.',
    'Falta dizer qual é o seu canal da Twitch. No PC, clique no ícone do NelonDeck perto do relógio e abra Instalar no celular e ajuda.': 'Falta indicar tu canal de Twitch. En el PC, haz clic en el icono de NelonDeck junto al reloj y abre Instalar en el móvil y ayuda.',
    'Chat conectado. As mensagens aparecem aqui.': 'Chat conectado. Los mensajes aparecen aquí.', 'Conectando ao chat.': 'Conectando al chat.',
    'Voltar aos controles': 'Volver a los controles', 'Configurações': 'Ajustes',
    'Abrir junto com o Windows': 'Abrir al iniciar Windows', 'Aguarde': 'Espera', 'Baixar do Google': 'Descargar de Google', 'Atualizar o app': 'Actualizar la app', 'Instalar no celular': 'Instalar en el móvil', 'Procurando.': 'Buscando.',
    'Falta a ferramenta do Google que conversa com o celular (cerca de 8 MB).': 'Falta la herramienta de Google que habla con el móvil (unos 8 MB).', 'Nenhum celular no cabo.': 'Ningún móvil conectado.',
    'Mais de um celular conectado. Deixe só um para instalar.': 'Hay más de un móvil conectado. Deja solo uno para instalar.',
    'Celular encontrado. Aceite o aviso "Permitir depuração USB" na tela dele e marque "Sempre permitir".': 'Móvil encontrado. Acepta "Permitir depuración USB" en su pantalla y marca "Permitir siempre".',
    'Celular encontrado, mas sem resposta. Reconecte o cabo.': 'Móvil encontrado, pero no responde. Vuelve a conectar el cable.', 'conectado, com o NelonDeck instalado.': 'conectado, con NelonDeck instalado.', 'conectado.': 'conectado.',
    'O NelonDeck foi fechado. Abra de novo no PC.': 'NelonDeck se cerró. Ábrelo de nuevo en el PC.', 'Canal salvo. Abra o Chat no celular.': 'Canal guardado. Abre Chat en el móvil.', 'Canal removido.': 'Canal eliminado.',
    'Esse nome de canal não existe na Twitch. Use só letras, números e _.': 'Ese nombre no es válido en Twitch. Usa solo letras, números y _.',
    'Instalando no celular. Olhe a tela dele, pode pedir confirmação.': 'Instalando en el móvil. Mira su pantalla, puede pedir confirmación.', 'Baixando a ferramenta do Google.': 'Descargando la herramienta de Google.',
    'Ferramenta pronta. Conecte o celular e aceite o aviso na tela dele.': 'Herramienta lista. Conecta el móvil y acepta el aviso en su pantalla.', 'Pronto! O NelonDeck está aberto no celular.': '¡Listo! NelonDeck está abierto en el móvil.',
    'Não consegui baixar a ferramenta do Google. Confira a internet e tente de novo.': 'No se pudo descargar la herramienta de Google. Revisa internet e inténtalo de nuevo.',
    'Nenhum celular no cabo. Confira a Depuração USB e se o cabo passa dados.': 'Ningún móvil conectado. Revisa la depuración USB y que el cable transmita datos.', 'Deixe só um celular conectado para instalar.': 'Deja solo un móvil conectado para instalar.',
    'O celular bloqueou. Nas Opções do desenvolvedor, ligue também "Instalar via USB" (comum em Xiaomi).': 'El móvil lo bloqueó. En Opciones de desarrollador, activa también "Instalar vía USB" (común en Xiaomi).',
    'Já existe outra versão do app no celular. Desinstale e tente de novo.': 'Ya hay otra versión de la app en el móvil. Desinstálala e inténtalo de nuevo.', 'O celular está sem espaço livre.': 'El móvil no tiene espacio libre.', 'O celular recusou a instalação.': 'El móvil rechazó la instalación.'
  }
};
var IDIOMA = (navigator.language || 'en').slice(0, 2).toLowerCase();
if (IDIOMA !== 'pt' && !IDIOMAS.hasOwnProperty(IDIOMA)) IDIOMA = 'en';
function T(s) { var d = IDIOMAS[IDIOMA]; return d && d.hasOwnProperty(s) ? d[s] : s; }
/** Traduz os textos que já estão no HTML. */
function traduzir(raiz) {
  document.documentElement.lang = IDIOMA === 'pt' ? 'pt-BR' : IDIOMA;
  var w = document.createTreeWalker(raiz, 4), n;
  while ((n = w.nextNode())) { var t = n.nodeValue.trim(); if (t && T(t) !== t) n.nodeValue = n.nodeValue.replace(t, T(t)); }
  [].forEach.call(raiz.querySelectorAll('[aria-label]'), function (e) { e.setAttribute('aria-label', T(e.getAttribute('aria-label'))); });
}
