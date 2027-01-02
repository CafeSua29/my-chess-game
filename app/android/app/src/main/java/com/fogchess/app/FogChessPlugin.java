package com.fogchess.app;

import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ApplicationInfo;
import android.graphics.Bitmap;
import android.graphics.Rect;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.util.AtomicFile;
import android.util.Base64;
import android.view.PixelCopy;
import android.view.View;
import androidx.core.content.FileProvider;
import com.getcapacitor.JSObject;
import com.getcapacitor.Plugin;
import com.getcapacitor.PluginCall;
import com.getcapacitor.PluginMethod;
import com.getcapacitor.annotation.CapacitorPlugin;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileNotFoundException;
import java.io.FileOutputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.function.Consumer;

/** What the page asks of Android: app/src/mobile/native.ts says what each call is for. */
@CapacitorPlugin(name = "FogChess")
public class FogChessPlugin extends Plugin {

    private ChessHost host;
    private boolean pageStarted;
    private PluginCall early;

    /**
     * Capacitor forgets every listener when Android tells it that a page starts, and Android may say so
     * after the page has begun to run: `environment`, the first call of the page, is answered after that.
     */
    synchronized void onPageStarted() {
        pageStarted = true;
        if (early != null) environment(early);
        early = null;
    }

    /** Only what `adb shell am start --es NAME VALUE` gives a build for tests: any app may start this one. */
    @PluginMethod
    public synchronized void environment(PluginCall call) {
        if (!pageStarted) {
            early = call;
            return;
        }
        JSObject values = new JSObject();
        Bundle given = getActivity().getIntent().getExtras();
        if (given != null && (getContext().getApplicationInfo().flags & ApplicationInfo.FLAG_DEBUGGABLE) != 0) {
            for (String name : given.keySet()) {
                if (name.startsWith("FOG_CHESS_")) values.put(name, given.getString(name));
            }
        }
        call.resolve(values);
    }

    // ---------- chess-host ----------

    @PluginMethod
    public void openHost(PluginCall call) {
        endHost();
        int run = call.getInt("run", 0);
        try {
            host = ChessHost.start(
                getContext(),
                (line) -> notifyListeners("line", new JSObject().put("run", run).put("line", line)),
                (reason) -> notifyListeners("gone", new JSObject().put("run", run).put("reason", reason))
            );
            call.resolve();
        } catch (IOException error) {
            call.reject(error.getMessage(), error);
        }
    }

    @PluginMethod
    public void sendToHost(PluginCall call) {
        if (host == null) {
            call.reject("no host runs");
            return;
        }
        host.send(call.getString("line", ""));
        call.resolve();
    }

    @PluginMethod
    public void closeHost(PluginCall call) {
        endHost();
        call.resolve();
    }

    private void endHost() {
        if (host != null) host.close();
        host = null;
    }

    @Override
    protected void handleOnDestroy() {
        endHost();
    }

    // ---------- files of the app ----------

    /** Written beside the old one and then put in its place, so that one of the two is always whole. */
    private AtomicFile kept(PluginCall call) throws IOException {
        String name = call.getString("name", "");
        if (!name.matches("[a-z.]+")) throw new IOException("not a name: " + name);
        File folder = new File(getContext().getFilesDir(), "kept");
        Files.createDirectories(folder.toPath());
        return new AtomicFile(new File(folder, name));
    }

    @PluginMethod
    public void readFile(PluginCall call) {
        try {
            JSObject found = new JSObject();
            try {
                found.put("text", new String(kept(call).readFully(), StandardCharsets.UTF_8));
            } catch (FileNotFoundException error) {
                // Nothing kept yet.
            }
            call.resolve(found);
        } catch (IOException error) {
            call.reject(error.getMessage(), error);
        }
    }

    @PluginMethod
    public void writeFile(PluginCall call) {
        try {
            AtomicFile file = kept(call);
            String text = call.getString("text");
            if (text == null) {
                file.delete();
            } else {
                FileOutputStream out = file.startWrite();
                try {
                    out.write(text.getBytes(StandardCharsets.UTF_8));
                    file.finishWrite(out);
                } catch (IOException error) {
                    file.failWrite(out);
                    throw error;
                }
            }
            call.resolve();
        } catch (IOException error) {
            call.reject(error.getMessage(), error);
        }
    }

    // ---------- pictures and files for others ----------

    @PluginMethod
    public void takeImage(PluginCall call) {
        picture(call, (png) -> call.resolve(new JSObject().put("png", Base64.encodeToString(png, Base64.NO_WRAP))));
    }

    @PluginMethod
    public void copyImage(PluginCall call) {
        picture(call, (png) -> {
            try {
                Uri image = share("board.png", png);
                ClipboardManager clipboard = (ClipboardManager) getContext().getSystemService(Context.CLIPBOARD_SERVICE);
                clipboard.setPrimaryClip(ClipData.newUri(getContext().getContentResolver(), "Fog Chess", image));
                call.resolve();
            } catch (IOException error) {
                call.reject(error.getMessage(), error);
            }
        });
    }

    /** The part of the page the call names, in points of CSS, as PNG. */
    private void picture(PluginCall call, Consumer<byte[]> use) {
        View page = getBridge().getWebView();
        float scale = getContext().getResources().getDisplayMetrics().density;
        int[] corner = new int[2];
        page.getLocationInWindow(corner);
        int left = corner[0] + Math.round(call.getFloat("x", 0f) * scale);
        int top = corner[1] + Math.round(call.getFloat("y", 0f) * scale);
        Rect part = new Rect(
            left,
            top,
            left + Math.round(call.getFloat("width", 0f) * scale),
            top + Math.round(call.getFloat("height", 0f) * scale)
        );
        if (!part.intersect(corner[0], corner[1], corner[0] + page.getWidth(), corner[1] + page.getHeight())) {
            call.reject("nothing of the page is there");
            return;
        }
        Bitmap image = Bitmap.createBitmap(part.width(), part.height(), Bitmap.Config.ARGB_8888);
        PixelCopy.request(
            getActivity().getWindow(),
            part,
            image,
            (result) -> {
                if (result != PixelCopy.SUCCESS) {
                    call.reject("the picture failed: " + result);
                    return;
                }
                ByteArrayOutputStream png = new ByteArrayOutputStream();
                image.compress(Bitmap.CompressFormat.PNG, 100, png);
                use.accept(png.toByteArray());
            },
            new Handler(Looper.getMainLooper())
        );
    }

    @PluginMethod
    public void shareFile(PluginCall call) {
        try {
            String type = call.getString("type", "application/octet-stream");
            Uri file = share(call.getString("name", "fog-chess"), Base64.decode(call.getString("data", ""), Base64.DEFAULT));
            Intent send = new Intent(Intent.ACTION_SEND).setType(type).putExtra(Intent.EXTRA_STREAM, file);
            send.setClipData(ClipData.newRawUri(null, file));
            send.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
            getActivity().startActivity(Intent.createChooser(send, null));
            call.resolve();
        } catch (IOException error) {
            call.reject(error.getMessage(), error);
        }
    }

    /** Writes a file other apps may read when they are given its address. */
    private Uri share(String name, byte[] bytes) throws IOException {
        File folder = new File(getContext().getCacheDir(), "shared");
        Files.createDirectories(folder.toPath());
        // The page made the name fit for a file; it must not lead out of the folder either.
        File file = new File(folder, new File(name).getName());
        Files.write(file.toPath(), bytes);
        return FileProvider.getUriForFile(getContext(), getContext().getPackageName() + ".fileprovider", file);
    }
}
