package com.fogchess.app;

import android.os.Bundle;
import android.webkit.WebView;
import androidx.activity.EdgeToEdge;
import androidx.core.splashscreen.SplashScreen;
import com.getcapacitor.BridgeActivity;
import com.getcapacitor.WebViewListener;

public class MainActivity extends BridgeActivity {

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        SplashScreen.installSplashScreen(this);
        registerPlugin(FogChessPlugin.class);
        super.onCreate(savedInstanceState);
        FogChessPlugin plugin = (FogChessPlugin) bridge.getPlugin("FogChess").getInstance();
        bridge.addWebViewListener(
            new WebViewListener() {
                @Override
                public void onPageStarted(WebView page) {
                    plugin.onPageStarted();
                }
            }
        );
        EdgeToEdge.enable(this);
    }
}
