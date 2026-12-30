package org.skyfoundation.player;

import android.content.ClipData;
import android.content.ContentResolver;
import android.content.Intent;
import android.net.Uri;
import android.os.CancellationSignal;
import android.os.Environment;
import android.os.Handler;
import android.os.Looper;
import android.os.ParcelFileDescriptor;
import android.provider.DocumentsContract;
import java.io.IOException;
import java.lang.ref.WeakReference;
import java.util.concurrent.ArrayBlockingQueue;
import java.util.concurrent.RejectedExecutionException;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;

/** Only an explicit file choice can introduce a pack or its source descriptor. */
final class PlayerPackSource implements Runnable {
    static final int PICK = 72, PICK_ZIP = 73;
    private static final Handler MAIN = new Handler(Looper.getMainLooper());
    private static final ThreadPoolExecutor JOBS = new ThreadPoolExecutor(
            1, 1, 15, TimeUnit.SECONDS, new ArrayBlockingQueue<>(1), r -> {
                Thread thread = new Thread(r, "SkyPackOpen");
                thread.setDaemon(true);
                return thread;
            });
    static { JOBS.allowCoreThreadTimeOut(true); }

    static Intent browser() {
        Intent view = new Intent(Intent.ACTION_VIEW,
                Uri.parse("https://github.com/PMDCollab/SpriteCollab"))
                .addCategory(Intent.CATEGORY_BROWSABLE);
        // Resolve a general HTTPS browser, even with a GitHub App Link installed.
        // The receiving browser gets the original fixed URL.
        view.setSelector(new Intent(Intent.ACTION_VIEW, Uri.parse("https:"))
                .addCategory(Intent.CATEGORY_BROWSABLE));
        return view;
    }

    static Intent picker(boolean zip) {
        // Local providers may advertise a ZIP as generic binary data. The
        // native reader validates the contents regardless of MIME or filename.
        Intent pick = new Intent(Intent.ACTION_OPEN_DOCUMENT)
                .addCategory(Intent.CATEGORY_OPENABLE)
                .setType("*/*")
                .putExtra(Intent.EXTRA_LOCAL_ONLY, true)
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        if (zip) {
            pick.putExtra(DocumentsContract.EXTRA_INITIAL_URI, DocumentsContract.buildDocumentUri(
                    "com.android.externalstorage.documents", "primary:" + Environment.DIRECTORY_DOWNLOADS));
        }
        return pick;
    }

    static Uri document(Intent data) {
        if (data == null) return null;
        Uri uri = data.getData();
        ClipData clip = data.getClipData();
        if (clip != null) {
            if (clip.getItemCount() != 1) return null;
            Uri single = clip.getItemAt(0).getUri();
            if (single == null || (uri != null && !single.equals(uri))) return null;
            uri = single;
        }
        return uri != null && ContentResolver.SCHEME_CONTENT.equals(uri.getScheme())
                && uri.getAuthority() != null && !uri.getAuthority().isEmpty() ? uri : null;
    }

    private final WeakReference<PlayerActivity> owner;
    private final ContentResolver resolver;
    private final CancellationSignal signal = new CancellationSignal();
    private final PlayerVisuals.Bridge bridge;
    private final Uri uri;
    private final long handle;
    private final int command;
    private final AtomicBoolean claimed = new AtomicBoolean();
    private volatile boolean cancelled;

    PlayerPackSource(PlayerActivity activity, PlayerVisuals.Bridge bridge, long handle, Uri uri,
            boolean zip) {
        owner = new WeakReference<>(activity);
        resolver = activity.getApplicationContext().getContentResolver();
        this.uri = uri;
        this.bridge = bridge;
        this.handle = handle;
        this.command = zip ? PlayerVisuals.IMPORT_ZIP : PlayerVisuals.IMPORT;
    }

    void start() {
        try { JOBS.execute(this); }
        catch (RejectedExecutionException busy) { finish(false); }
    }

    boolean cancel() {
        // A provider returning at the same instant must not install a file
        // after the UI acknowledged cancellation. Once handed off, the
        // transfer page owns cancellation.
        if (!claimed.compareAndSet(false, true)) return false;
        cancelled = true;
        if (JOBS.remove(this)) return true;
        // The provider may live in another process. Do not join it on the UI.
        Thread cancel = new Thread(signal::cancel, "SkyPackCancel");
        cancel.setDaemon(true);
        cancel.start();
        return true;
    }

    private void finish(boolean ok) {
        PlayerActivity host = owner.get();
        if (!cancelled && host != null) host.sourceOpened(this, ok);
    }

    @Override public void run() {
        if (cancelled) return;
        boolean accepted = false;
        try (ParcelFileDescriptor source = resolver.openFileDescriptor(uri, "r", signal)) {
            // JNI borrows the descriptor only for this call and duplicates it
            // before returning. A stale generation cannot affect another game.
            if (source != null && claimed.compareAndSet(false, true)) {
                accepted = bridge.call(handle, command, source.getFd(), new int[8], null) == 0;
            }
        } catch (IOException | RuntimeException ignored) {
            // Show a local failure without disclosing the URI or provider.
        }
        final boolean success = accepted;
        if (!cancelled) MAIN.post(() -> finish(success));
    }
}
