package org.skyfoundation.player;

import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageInfo;
import android.content.pm.PackageInstaller;
import android.content.pm.PackageManager;
import android.content.pm.Signature;
import android.os.Build;
import java.io.File;
import java.io.FileInputStream;
import java.io.IOException;
import java.io.OutputStream;

/** Private explicit callback. No exported install service and no file URI grants. */
public final class UpdateReceiver extends BroadcastReceiver {
    @SuppressWarnings("deprecation") // API 26 also needs the untyped overload.
    @Override public void onReceive(Context context, Intent intent) {
        int id = intent.getIntExtra(PackageInstaller.EXTRA_SESSION_ID, -1);
        int status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
        Intent prompt = status == PackageInstaller.STATUS_PENDING_USER_ACTION
                ? intent.getParcelableExtra(Intent.EXTRA_INTENT) : null;
        PlayerUpdates.result(id, prompt);
    }

    @SuppressWarnings("deprecation")
    private static Signature[] signers(PackageInfo info) {
        if (Build.VERSION.SDK_INT < 28) return info.signatures;
        return info.signingInfo == null ? null : info.signingInfo.getApkContentsSigners();
    }

    @SuppressWarnings("deprecation")
    static long code(PackageInfo info) {
        return Build.VERSION.SDK_INT >= 28 ? info.getLongVersionCode() : info.versionCode;
    }

    @SuppressWarnings("deprecation")
    static boolean verified(Context app, PlayerRelease release, File file) throws IOException {
        if (!release.matches(file)) return false;
        int flags = Build.VERSION.SDK_INT >= 28
                ? PackageManager.GET_SIGNING_CERTIFICATES : PackageManager.GET_SIGNATURES;
        PackageManager pm = app.getPackageManager();
        PackageInfo apk = pm.getPackageArchiveInfo(file.getAbsolutePath(), flags);
        if (apk == null || !app.getPackageName().equals(apk.packageName)
                || !release.version.equals(apk.versionName)) return false;
        try {
            PackageInfo here = pm.getPackageInfo(app.getPackageName(), flags);
            Signature[] existing = signers(here), next = signers(apk);
            return code(apk) > code(here) && PlayerRelease.newer(apk.versionName, here.versionName)
                    && existing != null && existing.length == 1 && next != null && next.length == 1
                    && existing[0].equals(next[0]);
        } catch (PackageManager.NameNotFoundException missing) { return false; }
    }

    static int stage(Context app, File file) throws IOException {
        PackageInstaller installer = app.getPackageManager().getPackageInstaller();
        PackageInstaller.SessionParams params = new PackageInstaller.SessionParams(
                PackageInstaller.SessionParams.MODE_FULL_INSTALL);
        params.setAppPackageName(app.getPackageName());
        params.setSize(file.length());
        if (Build.VERSION.SDK_INT >= 31) {
            params.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_REQUIRED);
        }
        int id = installer.createSession(params);
        try (PackageInstaller.Session session = installer.openSession(id);
                FileInputStream in = new FileInputStream(file);
                OutputStream out = session.openWrite("base.apk", 0, file.length())) {
            byte[] buf = new byte[65536];
            for (int n; (n = in.read(buf)) != -1;) out.write(buf, 0, n);
            session.fsync(out);
            return id;
        } catch (IOException | RuntimeException error) {
            installer.abandonSession(id);
            throw error;
        }
    }

    static void submit(Context app, int id) throws IOException {
        // The system fills in the status and the user confirmation Intent.
        int flags = PendingIntent.FLAG_UPDATE_CURRENT;
        if (Build.VERSION.SDK_INT >= 31) flags |= PendingIntent.FLAG_MUTABLE;
        PendingIntent callback = PendingIntent.getBroadcast(app, id,
                new Intent(app, UpdateReceiver.class), flags);
        try (PackageInstaller.Session session =
                app.getPackageManager().getPackageInstaller().openSession(id)) {
            session.commit(callback.getIntentSender());
        }
    }
}
