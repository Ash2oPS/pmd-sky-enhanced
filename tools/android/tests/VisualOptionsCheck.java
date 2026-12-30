package org.skyfoundation.player;

import static android.view.KeyEvent.*;
import static org.junit.Assert.*;
import static org.robolectric.Shadows.shadowOf;
import static org.robolectric.util.ReflectionHelpers.*;
import static org.skyfoundation.player.PlayerVisuals.*;

import android.app.Activity;
import android.content.ClipData;
import android.content.ContentProvider;
import android.content.ContentValues;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.os.Looper;
import android.os.ParcelFileDescriptor;
import android.view.MotionEvent;
import android.view.animation.Animation;
import android.view.animation.Transformation;
import java.io.File;
import java.io.FileNotFoundException;
import java.io.FileDescriptor;
import java.time.Duration;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.function.BooleanSupplier;
import org.junit.After;
import org.junit.Before;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.Robolectric;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.android.controller.ActivityController;
import org.robolectric.annotation.Config;
import org.robolectric.annotation.LooperMode;

/** Drive the real activity, clock, picker and view. Replace only the pack service. */
@RunWith(RobolectricTestRunner.class)
@Config(manifest = Config.NONE, sdk = 35, shadows = OptionsActivityCheck.Focus.class)
@LooperMode(LooperMode.Mode.PAUSED)
public final class VisualOptionsCheck {
    private static final long SESSION = 89;
    private static Uri source() { return Uri.parse("content://local.art/test.skypack"); }
    private final OptionsActivityCheck host = new OptionsActivityCheck();
    private final Service manager = new Service();
    private PlayerActivity activity;
    private ActivityController<PlayerActivity> controller;

    static final class Service implements PlayerVisuals.Bridge {
        int[] state = new int[8];
        int applies, imports, starts, cancels, polls, choice;
        boolean picker;

        void phase(int phase) { state[0] = phase; ++state[7]; }
        void install() { state[2] = state[3] = 1; state[1] = 100; phase(INSTALLED); }

        @Override public synchronized int call(long handle, int command, int arg, int[] out, char[] text) {
            assertEquals(SESSION, handle);
            assertEquals(8, out.length);
            int result = 0;
            if (command != CREDIT) assertNull(text);
            switch (command) {
                case STATUS: ++polls; break;
                case START:
                    ++starts;
                    if (picker) result = 1;
                    else phase(DOWNLOADING);
                    break;
                case IMPORT:
                    assertNotSame(Looper.getMainLooper(), Looper.myLooper());
                    // The Windows host uses HANDLEs, so do not pass its
                    // synthetic fd to the POSIX bridge.
                    ++imports;
                    phase(DOWNLOADING);
                    break;
                case PAUSE: phase(PAUSED); break;
                case RESUME: phase(DOWNLOADING); break;
                case CANCEL: ++cancels; break;
                case APPLY: choice = arg; ++applies; phase(SAVING); break;
                case CREDIT:
                    assertEquals(64, text.length);
                    assertTrue(arg >= 0 && arg < state[6]);
                    String line = "Auteur " + arg;
                    line.getChars(0, line.length(), text, 0);
                    result = line.length();
                    break;
                default: fail("Unexpected command");
            }
            System.arraycopy(state, 0, out, 0, out.length);
            return result;
        }
    }

    @Before public void setup() throws Exception {
        host.create();
        activity = getField(host, "activity");
        controller = getField(host, "controller");
        setField(activity, "visualBridge", manager);
        setField(activity, "visualHandle", SESSION);
    }

    @After public void close() {
        host.teardown();
        int before = manager.polls;
        tick();
        assertEquals(before, manager.polls);
    }

    private static void tick() { shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(130)); }
    private void press(int code) { host.tap(code); }
    private void click(int x, int y) { host.click(host.menu(), x, y); }
    private void verifyPageFade(long duration) {
        Animation fade = host.menu().getAnimation();
        assertEquals(duration, fade.getDuration());
        fade.initialize(1240, 1080, 1240, 1080);
        fade.setStartTime(10);
        Transformation frame = new Transformation();
        fade.getTransformation(10, frame);
        assertEquals(.55f, frame.getAlpha(), .001f);
        fade.getTransformation(10 + duration / 2, frame);
        assertTrue(frame.getAlpha() > .55f && frame.getAlpha() < 1f);
        fade.getTransformation(10 + duration, frame);
        assertEquals(1f, frame.getAlpha(), .001f);
    }

    private PlayerVisuals open() {
        host.open(false);
        host.menu().layout(0, 0, 1240, 1080);
        press(KEYCODE_DPAD_UP);
        assertEquals(PlayerOptions.VISUALS, host.draft().row);
        press(KEYCODE_BUTTON_A);
        assertEquals(PACK, host.draft().art.page);
        verifyPageFade(95);
        return host.draft().art;
    }

    @Test public void resumeInGameAndRejectContactsFromTheTransferPage() {
        PlayerVisuals art = open();
        assertEquals(UPDATE, art.row);
        click(1125, 322);
        assertEquals(UPDATE, art.row);
        press(KEYCODE_BUTTON_A);
        assertEquals(TRANSFER, art.page);
        assertEquals(1, manager.starts);
        manager.state[1] = 64;
        tick();
        assertEquals(64, art.percent());
        click(425, 508);
        assertEquals(PAUSED, art.phase());
        click(220, 990);
        assertEquals(DOWNLOADING, art.phase());
        manager.phase(INTERRUPTED);
        tick();
        assertEquals(INTERRUPTED, art.phase());
        press(KEYCODE_BUTTON_A);
        assertEquals(DOWNLOADING, art.phase());
        press(KEYCODE_BUTTON_B);
        assertEquals(PACK, art.page);
        verifyPageFade(85);
        activity.onBackPressed();
        assertEquals(OPTIONS, art.page);
        press(KEYCODE_BUTTON_B);
        assertNull(host.menu());
        int before = manager.polls;
        tick();
        assertEquals(before, manager.polls);
        art = open();
        press(KEYCODE_BUTTON_A);
        assertEquals(1, manager.starts);
        host.touch(host.menu(), MotionEvent.ACTION_DOWN, 300, 990);
        manager.phase(VERIFYING);
        tick();
        assertEquals(-1, art.hit(300, 990));
        manager.install();
        tick();
        host.touch(host.menu(), MotionEvent.ACTION_UP, 300, 990);
        assertEquals(PACK, art.page);
        assertEquals(PORTRAITS, art.row);
        assertEquals(0, art.faces + art.sprites + manager.applies);
        assertEquals(0, activity.input().sample());
    }

    @Test public void togglesAreIndependentAndOnlyACommitsTheDraft() {
        manager.install();
        PlayerVisuals art = open();
        click(1125, 322);
        click(1125, 412);
        assertEquals(1, art.faces);
        assertEquals(1, art.sprites);
        press(KEYCODE_BUTTON_B);
        assertEquals(0, manager.applies);
        press(KEYCODE_BUTTON_A);
        assertEquals(0, art.faces + art.sprites);
        click(699, 322);
        click(1125, 412);
        click(300, 980);
        assertEquals(6, manager.choice);
        assertEquals(SAVING, art.phase());
        press(KEYCODE_BUTTON_A);
        assertEquals(1, manager.applies);
        manager.phase(STORAGE);
        tick();
        assertTrue(art.saveError);
        assertEquals(PACK, art.page);
        assertEquals(2, art.faces);
        click(1125, 412);
        press(KEYCODE_BUTTON_A);
        assertEquals(2, manager.choice);
        manager.state[4] = 2;
        manager.phase(0);
        tick();
        assertEquals(OPTIONS, art.page);
        press(KEYCODE_BUTTON_A);
        assertEquals(2, art.faces);
        assertEquals(0, art.sprites);
        press(KEYCODE_DPAD_RIGHT);
        press(KEYCODE_BUTTON_A);
        assertEquals(0, manager.choice);
        manager.state[4] = 0;
        manager.phase(0);
        tick();
        assertEquals(OPTIONS, art.page);
        assertEquals(0, manager.starts);
    }

    @Test public void saveDuringUpdateWaitsForBothModesAndRechecksFailure() {
        manager.install();
        manager.phase(DOWNLOADING);
        PlayerVisuals art = open();
        press(KEYCODE_DPAD_RIGHT);
        press(KEYCODE_DPAD_DOWN);
        press(KEYCODE_DPAD_RIGHT);
        press(KEYCODE_BUTTON_A);
        assertEquals(5, manager.choice);
        tick();
        assertEquals(1, art.faces);
        assertEquals(1, art.sprites);
        manager.state[4] = 1;
        manager.phase(DOWNLOADING);
        tick();
        assertTrue(art.saveError);
        assertEquals(PACK, art.page);
        press(KEYCODE_BUTTON_A);
        manager.state[5] = 1;
        manager.phase(DOWNLOADING);
        tick();
        assertEquals(OPTIONS, art.page);
        assertTrue(art.active());
    }

    @Test public void rapidReopeningWhileSavingCannotRestoreAnOldMode() {
        manager.install();
        PlayerVisuals art = open();
        press(KEYCODE_DPAD_RIGHT);
        press(KEYCODE_BUTTON_A);
        assertEquals(SAVING, art.phase());
        press(KEYCODE_BUTTON_B);
        press(KEYCODE_BUTTON_A);
        assertEquals(1, art.faces);
        press(KEYCODE_BUTTON_B);
        press(KEYCODE_BUTTON_B);
        art = open();
        assertTrue(art.locked());
        manager.state[4] = 1;
        manager.phase(0);
        tick();
        assertEquals(PACK, art.page);
        assertEquals(1, art.faces);
        press(KEYCODE_BUTTON_A);
        assertEquals(1, manager.applies);
    }

    @Test public void partialPackAndCancellationKeepThePreviousChannels() {
        manager.state[3] = manager.state[5] = 1;
        PlayerVisuals art = open();
        assertEquals(SPRITES, art.row);
        press(KEYCODE_DPAD_UP);
        assertEquals(AUTHORS, art.row);
        click(1110, 322);
        assertEquals(0, art.faces);
        assertEquals(AUTHORS, art.row);
        click(320, 500);
        click(320, 590);
        assertEquals(1, manager.cancels);
        assertTrue(art.cancelling);
        press(KEYCODE_BUTTON_A);
        assertEquals(1, manager.cancels);
        manager.phase(0);
        tick();
        assertEquals(PACK, art.page);
        assertEquals(1, art.sprites);
        assertFalse(art.cancelling);
        assertEquals(0, manager.applies);
    }

    @Test public void creditsPageDoesNotJumpWhenProgressChanges() {
        manager.install();
        manager.phase(DOWNLOADING);
        manager.state[6] = 11;
        PlayerVisuals art = open();
        click(320, 592);
        assertEquals(CREDITS, art.page);
        assertEquals("Auteur 0", art.lines[0]);
        click(1125, 795);
        assertEquals("Auteur 9", art.lines[4]);
        manager.state[1] = 70;
        ++manager.state[7];
        tick();
        assertEquals(5, art.first);
        press(KEYCODE_DPAD_RIGHT);
        assertEquals("Auteur 10", art.lines[0]);
        assertEquals("", art.lines[1]);
        press(KEYCODE_DPAD_RIGHT);
        assertEquals(10, art.first);
        click(142, 795);
        assertEquals(5, art.first);
        manager.state[6] = 2;
        manager.install();
        tick();
        assertEquals(0, art.first);
        assertEquals("", art.lines[2]);
        press(KEYCODE_BUTTON_B);
        assertEquals(AUTHORS, art.row);
        assertEquals(PACK, art.page);
    }

    @Test public void pickerAcceptsOnlyAnExplicitSingleContentDocument() {
        manager.picker = true;
        PlayerVisuals art = open();
        press(KEYCODE_BUTTON_A);
        Intent pick = shadowOf(activity).getNextStartedActivity();
        assertEquals(Intent.ACTION_OPEN_DOCUMENT, pick.getAction());
        assertTrue(pick.hasCategory(Intent.CATEGORY_OPENABLE));
        assertTrue(pick.getBooleanExtra(Intent.EXTRA_LOCAL_ONLY, false));
        assertEquals(Intent.FLAG_GRANT_READ_URI_PERMISSION, pick.getFlags());
        activity.onActivityResult(PlayerPackSource.PICK, Activity.RESULT_CANCELED, null);
        assertFalse(art.opening || art.fileError);
        activity.onActivityResult(PlayerPackSource.PICK, Activity.RESULT_OK, new Intent().setData(source()));
        assertFalse(art.opening);
        press(KEYCODE_BUTTON_A);
        Intent bad = new Intent().setData(Uri.parse("file:///untrusted"));
        activity.onActivityResult(PlayerPackSource.PICK, Activity.RESULT_OK, bad);
        assertTrue(art.fileError);
        assertTrue(art.showPicker());
        ClipData clip = ClipData.newRawUri("one", source());
        Intent single = new Intent();
        single.setClipData(clip);
        bad.setClipData(clip);
        assertEquals(source(), PlayerPackSource.document(single));
        assertNull(PlayerPackSource.document(bad));
        clip.addItem(new ClipData.Item(source()));
        assertNull(PlayerPackSource.document(single.setData(source())));
        assertEquals(0, manager.imports);
    }

    public static final class Documents extends ContentProvider {
        volatile File input;
        volatile boolean opened, onMain;
        volatile FileDescriptor fd;
        final CountDownLatch gate = new CountDownLatch(1);
        @Override public boolean onCreate() { return true; }
        @Override public String getType(Uri uri) { return "application/octet-stream"; }
        @Override public Cursor query(Uri uri, String[] columns, String selection,
                String[] args, String order) { return null; }
        @Override public Uri insert(Uri uri, ContentValues values) { throw new AssertionError(); }
        @Override public int update(Uri uri, ContentValues values, String query, String[] args) {
            throw new AssertionError();
        }
        @Override public int delete(Uri uri, String query, String[] args) { throw new AssertionError(); }
        @Override public ParcelFileDescriptor openFile(Uri uri, String mode) throws FileNotFoundException {
            onMain = Looper.myLooper() == Looper.getMainLooper();
            opened = true;
            if (!uri.equals(source()) || !mode.equals("r") || onMain) throw new FileNotFoundException();
            try {
                if (!gate.await(10, TimeUnit.SECONDS)) throw new FileNotFoundException();
            } catch (InterruptedException stopped) { throw new FileNotFoundException(); }
            ParcelFileDescriptor file = ParcelFileDescriptor.open(input, ParcelFileDescriptor.MODE_READ_ONLY);
            fd = file.getFileDescriptor();
            return file;
        }
    }

    private void await(BooleanSupplier done) throws InterruptedException {
        long end = System.nanoTime() + TimeUnit.SECONDS.toNanos(10);
        while (!done.getAsBoolean()) {
            if (System.nanoTime() >= end) throw new AssertionError("document provider timeout");
            tick();
            Thread.sleep(5);
        }
    }

    private void choose(boolean cancel) throws Exception {
        Documents documents = Robolectric.setupContentProvider(Documents.class, source().getAuthority());
        documents.input = File.createTempFile("pack", ".skypack", activity.getCacheDir());
        manager.install();
        PlayerVisuals art = open();
        press(KEYCODE_DPAD_RIGHT);
        assertEquals(1, art.faces);
        press(KEYCODE_DPAD_DOWN);
        press(KEYCODE_DPAD_DOWN);
        if (cancel) click(410, 792);
        else press(KEYCODE_BUTTON_X);
        assertNotNull(shadowOf(activity).getNextStartedActivity());
        controller.pause();
        activity.onActivityResult(PlayerPackSource.PICK, Activity.RESULT_OK, new Intent().setData(source()));
        controller.resume();
        try {
            await(() -> documents.opened);
            assertFalse(documents.onMain);
            assertTrue(art.opening);
            press(KEYCODE_BUTTON_A);
            assertEquals(0, manager.starts);
            if (cancel) press(KEYCODE_BUTTON_B);
        } finally { documents.gate.countDown(); }
        await(() -> documents.fd != null && !documents.fd.valid() && !art.opening);
        assertEquals(cancel ? PACK : TRANSFER, art.page);
        assertEquals(1, art.faces);
        assertEquals(cancel ? 0 : 1, manager.imports);
        assertEquals(0, manager.applies);
        assertSame(host.menu(), getField(activity, "menu"));
    }

    @Test public void sourceCanChangeWhileAnotherPackRemainsInstalled() throws Exception {
        choose(false);
    }

    @Test public void lateProviderCannotInstallAfterCancellation() throws Exception {
        choose(true);
    }
}
