package com.fogchess.app;

import android.content.Context;
import android.content.pm.PackageManager;
import android.system.ErrnoException;
import android.system.Os;
import android.util.Log;
import java.io.BufferedReader;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.function.Consumer;
import java.util.zip.ZipEntry;
import java.util.zip.ZipInputStream;

/**
 * chess-host as a process of its own, spoken to in lines of JSON, like the app for computers runs it.
 *
 * <p>Android starts programs only out of the folder it unpacked the native libraries of the package
 * into. So chess-host and the engines are in the package under names of libraries
 * (scripts/lib/apk.mjs); where an engine looks for its files by their own names, it finds links.
 */
final class ChessHost {

    private static final String TAG = "chess-host";

    private final Process process;
    /** The host reads nothing while it thinks: whoever writes must not be the thread of the plugins. */
    private final ExecutorService writer = Executors.newSingleThreadExecutor();

    private ChessHost(Process process) {
        this.process = process;
    }

    /** Starts the host. `onLine` gets what it says; `onGone`, once, that it stopped. */
    static ChessHost start(Context context, Consumer<String> onLine, Consumer<String> onGone) throws IOException {
        File programs = new File(context.getApplicationInfo().nativeLibraryDir);
        File files = context.getFilesDir();
        File pikafish = new File(files, "engines/pikafish");
        link(new File(programs, "libpikafish.so"), new File(pikafish, "pikafish"));
        link(new File(programs, "libpikafish_nnue.so"), new File(pikafish, "pikafish.nnue"));
        ProcessBuilder builder = new ProcessBuilder(
            new File(programs, "libchess_host.so").getPath(),
            "--data",
            unpackData(context).getPath(),
            "--fsf",
            new File(programs, "libfairy_stockfish.so").getPath(),
            "--stockfish",
            new File(programs, "libstockfish.so").getPath(),
            "--pikafish",
            new File(pikafish, "pikafish").getPath(),
            "--saves",
            new File(files, "saves").getPath()
        );
        builder.directory(files);
        // Without it the folder for temporary files is one no app may write to.
        builder.environment().put("TMPDIR", context.getCacheDir().getPath());
        Process process = builder.start();
        ChessHost host = new ChessHost(process);
        new Thread(() -> read(process.getErrorStream(), (line) -> Log.i(TAG, line)), "chess-host log").start();
        new Thread(
            () -> {
                read(process.getInputStream(), onLine);
                host.writer.shutdown();
                onGone.accept("the chess host stopped" + code(process));
            },
            "chess-host"
        ).start();
        return host;
    }

    void send(String line) {
        byte[] bytes = (line + "\n").getBytes(StandardCharsets.UTF_8);
        if (writer.isShutdown()) return;
        writer.execute(() -> {
            try {
                OutputStream input = process.getOutputStream();
                input.write(bytes);
                input.flush();
            } catch (IOException error) {
                // It ended: `onGone` says so.
                Log.i(TAG, "not heard: " + error.getMessage());
            }
        });
    }

    /** Ends it, engines and all: they quit when nobody writes to them any more. */
    void close() {
        process.destroy();
    }

    private static void read(InputStream stream, Consumer<String> onLine) {
        try (BufferedReader reader = new BufferedReader(new InputStreamReader(stream, StandardCharsets.UTF_8))) {
            for (String line = reader.readLine(); line != null; line = reader.readLine()) onLine.accept(line);
        } catch (IOException error) {
            Log.i(TAG, "no more to read: " + error.getMessage());
        }
    }

    private static String code(Process process) {
        try {
            return " (code " + process.waitFor() + ")";
        } catch (InterruptedException error) {
            return "";
        }
    }

    /** Makes `link` lead to `target`, which is somewhere else after each update of the app. */
    private static void link(File target, File link) throws IOException {
        Files.createDirectories(link.getParentFile().toPath());
        Files.deleteIfExists(link.toPath());
        try {
            Os.symlink(target.getPath(), link.getPath());
        } catch (ErrnoException error) {
            throw new IOException("no link to " + target.getName(), error);
        }
    }

    /** The pieces, variants and so on (data/) as files: unpacked once after each update of the app. */
    private static File unpackData(Context context) throws IOException {
        long installed;
        try {
            installed = context.getPackageManager().getPackageInfo(context.getPackageName(), 0).lastUpdateTime;
        } catch (PackageManager.NameNotFoundException error) {
            throw new IOException(error);
        }
        File root = new File(context.getFilesDir(), "data");
        File whole = new File(root, String.valueOf(installed));
        File data = new File(whole, "data");
        if (data.exists()) return data;
        delete(root);
        File partial = new File(root, "partial");
        try (ZipInputStream zip = new ZipInputStream(context.getAssets().open("data.zip"))) {
            for (ZipEntry entry = zip.getNextEntry(); entry != null; entry = zip.getNextEntry()) {
                File file = new File(partial, entry.getName());
                Files.createDirectories(file.getParentFile().toPath());
                try (OutputStream out = new FileOutputStream(file)) {
                    byte[] buffer = new byte[16 * 1024];
                    for (int count = zip.read(buffer); count > 0; count = zip.read(buffer)) out.write(buffer, 0, count);
                }
            }
        }
        if (!partial.renameTo(whole)) throw new IOException("the data could not be put in place");
        return data;
    }

    private static void delete(File file) {
        File[] inside = file.listFiles();
        for (File entry : inside == null ? new File[0] : inside) delete(entry);
        // One that stays is found again after the next update.
        file.delete();
    }
}
