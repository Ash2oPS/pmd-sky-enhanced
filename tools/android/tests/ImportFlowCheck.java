package org.skyfoundation.player;

import static org.junit.Assert.*;
import static org.robolectric.Shadows.shadowOf;
import static org.skyfoundation.player.ImportActivity.*;

import android.app.Activity;
import android.content.ClipData;
import android.content.ContentProvider;
import android.content.ContentValues;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.os.Looper;
import android.os.ParcelFileDescriptor;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.ViewGroup;
import java.io.File;
import java.io.FileNotFoundException;
import java.io.RandomAccessFile;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.Duration;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.function.BooleanSupplier;
import org.junit.After;
import org.junit.Before;
import org.junit.Test;
import org.junit.Assume;
import org.junit.runner.RunWith;
import org.robolectric.Robolectric;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.RuntimeEnvironment;
import org.robolectric.android.controller.ActivityController;
import org.robolectric.annotation.Config;
import org.robolectric.annotation.LooperMode;
import org.robolectric.shadows.ShadowActivity;

/** Desktop-only activity test. The picker is simulated. The importer and JNI are real. */
@RunWith(RobolectricTestRunner.class)
@Config(manifest = Config.NONE, sdk = 35, qualifiers = "w960dp-h540dp-land-mdpi")
@LooperMode(LooperMode.Mode.PAUSED)
public final class ImportFlowCheck {
    private static final String AUTHORITY = "local.cartridge";
    private static Uri document() { return Uri.parse("content://" + AUTHORITY + "/sample.nds"); }
    private static final byte[] SENTINEL = {1, 5, 2, 8};
    private ActivityController<ImportActivity> controller;
    private ImportActivity activity;
    private Documents documents;
    private Path root, sentinel;

    // Only the test can set the input. No document path is ever taken from an intent.
    public static final class Documents extends ContentProvider {
        volatile File input;
        volatile int opens;
        volatile boolean onMain;
        final CountDownLatch gate = new CountDownLatch(1);
        volatile boolean blocked;
        @Override public boolean onCreate() { return true; }
        @Override public String getType(Uri uri) { return "application/octet-stream"; }
        @Override public Cursor query(Uri uri, String[] columns, String selection,
                String[] args, String order) { return null; }
        @Override public Uri insert(Uri uri, ContentValues values) { throw new AssertionError(); }
        @Override public int update(Uri uri, ContentValues values, String query, String[] args) {
            throw new AssertionError();
        }
        @Override public int delete(Uri uri, String query, String[] args) { throw new AssertionError(); }
        @Override public ParcelFileDescriptor openFile(Uri uri, String mode)
                throws FileNotFoundException {
            onMain |= Looper.myLooper() == Looper.getMainLooper();
            opens++;
            if (!document().equals(uri) || !"r".equals(mode) || input == null)
                throw new FileNotFoundException();
            if (blocked) {
                try {
                    if (!gate.await(10, TimeUnit.SECONDS)) throw new FileNotFoundException();
                } catch (InterruptedException stopped) {
                    Thread.currentThread().interrupt();
                    throw new FileNotFoundException();
                }
            }
            return ParcelFileDescriptor.open(input, ParcelFileDescriptor.MODE_READ_ONLY);
        }
    }

    private static void advance(long ms) {
        shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(ms));
    }

    private static void await(BooleanSupplier done) throws InterruptedException {
        long end = System.nanoTime() + TimeUnit.SECONDS.toNanos(20);
        while (!done.getAsBoolean()) {
            if (System.nanoTime() >= end) throw new AssertionError("activity deadline");
            advance(20);
            Thread.sleep(5);
        }
    }

    @Before public void fresh() throws Exception {
        root = RuntimeEnvironment.getApplication().getFilesDir().toPath().toRealPath();
        assertTrue(root.startsWith(Path.of(System.getProperty("java.io.tmpdir")).toRealPath()));
        assertTrue(CartridgeImport.canInstall(root.toFile()));
        sentinel = root.resolve("unrelated-slot.sav");
        Files.write(sentinel, SENTINEL, java.nio.file.StandardOpenOption.CREATE_NEW);
        documents = Robolectric.setupContentProvider(Documents.class, AUTHORITY);
    }

    @After public void cleanup() throws Exception {
        if (documents != null) {
            documents.gate.countDown();
            assertFalse(documents.onMain);
            if (controller != null) controller.close();
            assertArrayEquals(SENTINEL, Files.readAllBytes(sentinel));
        }
    }

    private void start(String audio) {
        Intent untrusted = new Intent(Intent.ACTION_VIEW, document());
        untrusted.putExtra("audio_profile", audio).putExtra("ignored", true);
        controller = Robolectric.buildActivity(ImportActivity.class, untrusted).setup();
        activity = controller.get();
    }

    private void ready() throws Exception {
        start("original");
        await(() -> activity.state == READY);
        advance(200);
        assertFalse(activity.picking);
        assertEquals(0, documents.opens);
        assertNull(shadowOf(activity).peekNextStartedActivity());
    }

    private void key(int code) {
        assertTrue(activity.dispatchKeyEvent(new KeyEvent(KeyEvent.ACTION_DOWN, code)));
        assertTrue(activity.dispatchKeyEvent(new KeyEvent(KeyEvent.ACTION_UP, code)));
    }

    private void picker() {
        key(KeyEvent.KEYCODE_BUTTON_A);
        assertTrue(activity.picking);
        ShadowActivity.IntentForResult request = shadowOf(activity).getNextStartedActivityForResult();
        assertEquals(PICK, request.requestCode);
        Intent intent = request.intent;
        assertEquals(Intent.ACTION_OPEN_DOCUMENT, intent.getAction());
        assertTrue(intent.hasCategory(Intent.CATEGORY_OPENABLE));
        assertEquals("*/*", intent.getType());
        assertTrue(intent.getBooleanExtra(Intent.EXTRA_LOCAL_ONLY, false));
        assertEquals(Intent.FLAG_GRANT_READ_URI_PERMISSION, intent.getFlags());
        assertNull(intent.getData());
        shadowOf(activity).getNextStartedActivity();
    }

    private void result() {
        activity.onActivityResult(PICK, Activity.RESULT_OK, new Intent().setData(document()));
    }

    private void unpublished() {
        assertTrue(CartridgeImport.canInstall(root.toFile()));
        assertFalse(Files.exists(root.resolve(".cartridge-pending")));
        assertNull(shadowOf(activity).peekNextStartedActivity());
    }

    private ImportView screen() {
        return (ImportView) ((ViewGroup)activity.findViewById(android.R.id.content)).getChildAt(0);
    }

    private static void touch(ImportView screen, int action, int x, int y) {
        MotionEvent e = MotionEvent.obtain(0, 0, action, x, y, 0);
        try { screen.dispatchTouchEvent(e); }
        finally { e.recycle(); }
    }

    @Test public void pickerSurvivesRecreationAndRejectsDuplicateAndForeignResults() throws Exception {
        ready();
        result();
        assertEquals(0, documents.opens);
        picker();
        key(KeyEvent.KEYCODE_ENTER);
        assertNull(shadowOf(activity).peekNextStartedActivityForResult());
        controller.recreate();
        activity = controller.get();
        assertTrue(activity.picking);
        activity.onActivityResult(PICK+1, Activity.RESULT_OK, new Intent().setData(document()));
        assertTrue(activity.picking);
        activity.onActivityResult(PICK, Activity.RESULT_CANCELED, null);
        assertFalse(activity.picking);
        assertEquals(READY, activity.state);
        result();
        assertEquals(0, documents.opens);
        unpublished();
        key(KeyEvent.KEYCODE_BUTTON_B);
        await(activity::isFinishing);
    }

    @Test public void touchTargetsRespectLetterboxingAndDragCancellation() throws Exception {
        ready();
        ImportView view = screen();
        view.layout(0, 0, 1200, 540);
        touch(view, MotionEvent.ACTION_DOWN, 600, 375);
        touch(view, MotionEvent.ACTION_MOVE, 25, 375);
        touch(view, MotionEvent.ACTION_UP, 600, 375);
        assertFalse(activity.picking);
        touch(view, MotionEvent.ACTION_DOWN, 450, 375);
        touch(view, MotionEvent.ACTION_UP, 450, 375);
        assertFalse(activity.picking);
        touch(view, MotionEvent.ACTION_DOWN, 600, 375);
        touch(view, MotionEvent.ACTION_UP, 600, 375);
        assertTrue(activity.picking);
        activity.onActivityResult(PICK, Activity.RESULT_CANCELED, null);
        touch(view, MotionEvent.ACTION_DOWN, 850, 375);
        touch(view, MotionEvent.ACTION_UP, 850, 375);
        await(activity::isFinishing);
    }

    @Test public void refuseNonContentAndMultipleSelectionsBeforeOpening() throws Exception {
        ready();
        Intent conflict = new Intent().setData(document());
        conflict.setClipData(ClipData.newRawUri("other", Uri.parse("content://other/file")));
        Intent multiple = new Intent();
        ClipData clips = ClipData.newRawUri("first", document());
        clips.addItem(new ClipData.Item(document()));
        multiple.setClipData(clips);
        for (Intent candidate : new Intent[]{null, new Intent(), new Intent().setData(Uri.parse("file:///bad")),
                conflict, multiple}) {
            picker();
            activity.onActivityResult(PICK, Activity.RESULT_OK, candidate);
            assertEquals(INVALID, activity.state);
            assertEquals(0, documents.opens);
            unpublished();
        }
    }

    @Test public void failedProviderAndTruncatedFilePermitRetry() throws Exception {
        ready();
        picker();
        result();
        await(() -> activity.state == IO_ERROR);
        unpublished();
        controller.recreate();
        activity = controller.get();
        await(() -> activity.state == IO_ERROR);
        documents.input = sentinel.toFile();
        picker();
        Intent single = new Intent();
        single.setClipData(ClipData.newRawUri("one", document()));
        activity.onActivityResult(PICK, Activity.RESULT_OK, single);
        await(() -> activity.state == INVALID);
        controller.recreate();
        activity = controller.get();
        await(() -> activity.state == INVALID);
        unpublished();
        assertEquals(2, documents.opens);
    }

    @Test public void cancelBlockedProviderWithoutPublishing() throws Exception {
        ready();
        documents.input = sentinel.toFile();
        documents.blocked = true;
        picker();
        result();
        await(() -> documents.opens == 1);
        assertEquals(BUSY, activity.state);
        key(KeyEvent.KEYCODE_ENTER);
        assertFalse(activity.picking);
        key(KeyEvent.KEYCODE_BUTTON_B);
        documents.gate.countDown();
        await(() -> activity.state == READY);
        unpublished();
    }

    @Test public void destructionDuringOpenDoesNotPublishOrRestartSelection() throws Exception {
        ready();
        documents.input = sentinel.toFile();
        documents.blocked = true;
        picker();
        result();
        await(() -> documents.opens == 1);
        ImportActivity old = activity;
        controller.recreate();
        activity = controller.get();
        documents.gate.countDown();
        await(() -> activity.state == READY);
        assertTrue(old.isDestroyed());
        assertFalse(activity.picking);
        assertEquals(1, documents.opens);
        unpublished();
    }

    @Test public void restartCleansUncommittedPairOnly() throws Exception {
        Path pending = Files.createDirectory(root.resolve(".cartridge-pending"));
        Files.write(pending.resolve("game.nds"), SENTINEL);
        Files.write(pending.resolve("game.sha256"), SENTINEL);
        ready();
        unpublished();
    }

    @Test public void structuralMatchAloneCannotLaunchThePlayer() throws Exception {
        Path active = Files.createDirectory(root.resolve("cartridge"));
        Path image = active.resolve("game.nds");
        try (RandomAccessFile file = new RandomAccessFile(image.toFile(), "rw")) {
            file.setLength(CartridgeImport.SIZE);
        }
        Path tag = active.resolve("game.sha256");
        String invalid = "0".repeat(64);
        Files.writeString(tag, invalid);
        assertTrue(CartridgeImport.installed(root.toFile()));
        start(null);
        await(() -> activity.state == OCCUPIED);
        assertEquals(0, documents.opens);
        assertEquals(invalid, Files.readString(tag));
        assertEquals(CartridgeImport.SIZE, Files.size(image));
        assertNull(shadowOf(activity).peekNextStartedActivity());
    }

    @Test public void partialInstallIsPreservedAndRechecked() throws Exception {
        Path legacy = root.resolve("game.nds");
        Files.write(legacy, SENTINEL);
        start(null);
        await(() -> activity.state == OCCUPIED);
        key(KeyEvent.KEYCODE_BUTTON_A);
        await(() -> activity.state == OCCUPIED);
        assertArrayEquals(SENTINEL, Files.readAllBytes(legacy));
        assertEquals(0, documents.opens);
        assertFalse(activity.picking);
        assertNull(shadowOf(activity).peekNextStartedActivity());
    }

    private void handoff(String profile) throws Exception {
        await(activity::isFinishing);
        Intent player = shadowOf(activity).getNextStartedActivity();
        assertNotNull(player);
        assertEquals(PlayerActivity.class.getName(), player.getComponent().getClassName());
        assertNull(player.getData());
        assertFalse(player.hasExtra("ignored"));
        assertEquals(profile, player.getStringExtra("audio_profile"));
        assertNull(shadowOf(activity).peekNextStartedActivity());
    }

    @Test public void verifiedImportWaitsForResumeThenRelaunchesOffline() throws Exception {
        String image = System.getProperty("sky.test.image");
        Assume.assumeTrue(image != null);
        ready();
        documents.input = new File(image);
        picker();
        controller.pause();
        result();
        await(() -> CartridgeImport.installed(root.toFile()));
        advance(300);
        assertNull(shadowOf(activity).peekNextStartedActivity());
        controller.resume();
        handoff("original");
        assertTrue(CartridgeImport.valid(root.toFile()));
        assertEquals(-1L, Files.mismatch(Path.of(image), root.resolve("cartridge/game.nds")));
        assertFalse(Files.exists(root.resolve(".cartridge-pending")));
        controller.close();
        start("unsupported");
        handoff(null);
        assertEquals(1, documents.opens);
        assertTrue(CartridgeImport.valid(root.toFile()));
    }
}
