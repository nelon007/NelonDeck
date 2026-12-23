#!/bin/sh
# Gera o NelonDeck.apk. Precisa do Android SDK (build-tools 34, plataforma 25), do r8.jar e de uma chave sua.
# Uso: BT=.../build-tools/34.0.0 JAR=.../android-25/android.jar R8=.../r8.jar CHAVE=minha.jks SENHA=... ./gerar.sh
set -e
cd "$(dirname "$0")"
W=$(mktemp -d); mkdir "$W/c"
"$BT/aapt" package -f -M AndroidManifest.xml -S res -I "$JAR" -F "$W/u.apk"
javac -encoding UTF-8 -g -nowarn -source 8 -target 8 -bootclasspath "$JAR" -d "$W/c" src/br/painel/Tela.java
java -cp "$R8" com.android.tools.r8.D8 --release --min-api 21 --lib "$JAR" --output "$W" $(find "$W/c" -name '*.class')
(cd "$W" && "$BT/aapt" add u.apk classes.dex && "$BT/zipalign" -f 4 u.apk a.apk)
"$BT/apksigner" sign --ks "$CHAVE" --ks-pass "pass:$SENHA" --v4-signing-enabled false --out NelonDeck.apk "$W/a.apk"
