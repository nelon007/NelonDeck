package br.painel;

import android.app.Activity;
import android.content.Intent;
import android.graphics.Color;
import android.os.Bundle;
import android.os.Handler;
import android.provider.Settings;
import android.view.View;
import android.view.WindowManager;
import android.webkit.WebView;
import android.webkit.WebViewClient;

import java.util.Locale;

/** Mostra em tela cheia a página que o NelonDeck.exe entrega pelo cabo. */
public class Tela extends Activity {
    private static final String PC = "http://127.0.0.1:8787/";
    private static String espera() {
        String i = Locale.getDefault().getLanguage();
        String[] t = i.equals("pt") ? new String[] {"Esperando o PC", "Confira o cabo e se o NelonDeck está aberto no computador"}
                : i.equals("es") ? new String[] {"Esperando al PC", "Revisa el cable y que NelonDeck esté abierto en el ordenador"}
                : new String[] {"Waiting for the PC", "Check the cable and that NelonDeck is open on the computer"};
        return "<body style='background:#000;color:#7d8790;font:22px sans-serif;text-align:center;padding-top:120px'>" + t[0] + "<br><small>" + t[1] + "</small>";
    }

    private final Handler relogio = new Handler();
    private final Runnable tentarDeNovo = new Runnable() {
        public void run() { web.loadUrl(PC); }
    };
    private WebView web;
    private int voltas;
    private long ultimaVolta;

    @Override
    protected void onCreate(Bundle b) {
        super.onCreate(b);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        web = new WebView(this);
        web.setBackgroundColor(Color.BLACK);
        web.getSettings().setJavaScriptEnabled(true);
        web.setWebViewClient(new WebViewClient() {
            @Override
            public boolean shouldOverrideUrlLoading(WebView v, String url) {
                return !url.startsWith(PC); // nada além do painel abre aqui
            }

            @Override
            @SuppressWarnings("deprecation")
            public void onReceivedError(WebView v, int codigo, String texto, String url) {
                if (!url.equals(PC)) return;
                v.loadDataWithBaseURL(null, espera(), "text/html", "utf-8", null);
                relogio.postDelayed(tentarDeNovo, 3000);
            }
        });
        setContentView(web);
        web.loadUrl(PC);
    }

    @Override
    public void onWindowFocusChanged(boolean foco) {
        super.onWindowFocusChanged(foco);
        if (foco) web.setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_FULLSCREEN
                | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
    }

    /** Saída: apertar Voltar 5 vezes seguidas abre as Configurações do Android. */
    @Override
    public void onBackPressed() {
        long agora = System.currentTimeMillis();
        voltas = agora - ultimaVolta < 1500 ? voltas + 1 : 1;
        ultimaVolta = agora;
        if (voltas == 5) {
            voltas = 0;
            startActivity(new Intent(Settings.ACTION_SETTINGS));
        }
    }
}
