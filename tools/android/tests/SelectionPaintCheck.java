package org.skyfoundation.player;

import static org.junit.Assert.*;
import static org.robolectric.Shadows.shadowOf;
import static org.robolectric.util.ReflectionHelpers.*;
import static org.skyfoundation.player.PlayerSaves.*;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.media.AudioTrack;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.View;
import android.widget.FrameLayout;
import java.awt.image.BufferedImage;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.time.Duration;
import java.util.Arrays;
import java.util.concurrent.TimeUnit;
import java.util.function.BooleanSupplier;
import javax.imageio.ImageIO;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.Robolectric;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.RuntimeEnvironment;
import org.robolectric.android.controller.ActivityController;
import org.robolectric.annotation.Config;
import org.robolectric.annotation.GraphicsMode;
import org.robolectric.annotation.LooperMode;
import org.robolectric.shadows.ShadowAudioTrack;

/** Real engine thread and native Android Canvas on a host with no device,
 * speaker or system window. Read guest images from the publication queue. */
@RunWith(RobolectricTestRunner.class)
@Config(manifest = Config.NONE, sdk = 35, shadows = OptionsActivityCheck.Focus.class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@LooperMode(LooperMode.Mode.PAUSED)
public final class SelectionPaintCheck {
    private static void await(BooleanSupplier done) throws InterruptedException {
        long limit = System.nanoTime() + TimeUnit.SECONDS.toNanos(25);
        while (!done.getAsBoolean()) {
            if (System.nanoTime() > limit) throw new AssertionError("selection activity deadline");
            shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(20));
            Thread.sleep(5);
        }
        shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(175));
    }

    private static int[] raster(PlayerSavePanel panel, int w, int h) {
        panel.measure(View.MeasureSpec.makeMeasureSpec(w, View.MeasureSpec.EXACTLY),
                View.MeasureSpec.makeMeasureSpec(h, View.MeasureSpec.EXACTLY));
        panel.layout(0, 0, w, h);
        Bitmap result = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888);
        Canvas canvas = new Canvas(result);
        panel.draw(canvas);
        int[] actual = new int[w * h];
        result.getPixels(actual, 0, w, 0, 0, w, h);
        result.recycle();
        return actual;
    }

    private static void draw(PlayerSaves saves, boolean detail, int w, int h, String name)
            throws Exception {
        PlayerSavePanel panel = getField(saves, detail ? "bottom" : "top");
        int[] actual = raster(panel, w, h);
        int[] source = getField(saves, "pixels");
        int start = detail ? HEADER + WIDTH * HEIGHT : HEADER;
        if (panel.editing()) {
            for (int y = 0; y < h; y++) {
                if (y >= 432 && y < 572) continue;
                assertEquals("content outside editor", -1, Arrays.mismatch(actual, y * w, (y + 1) * w,
                        source, start + y * w, start + (y + 1) * w));
            }
            assertEquals(0xff172338, actual[498 * w + 1600]);
        } else if (h == HEIGHT) {
            assertEquals("Android changed the native drawing", -1,
                    Arrays.mismatch(actual, 0, actual.length, source, start, start + w * h));
        } else {
            // At half scale every output pixel must be an unfiltered native texel.
            int misses = 0;
            for (int y = 0; y < h; y++) for (int x = 0; x < w; x++) {
                int at = start + 2 * y * WIDTH + 2 * x, p = actual[y * w + x];
                if (p != source[at] && p != source[at + 1]
                        && p != source[at + WIDTH] && p != source[at + WIDTH + 1]) misses++;
            }
            assertEquals("interpolated pixels", 0, misses);
        }
        capture(actual, w, h, name);
    }

    private static void capture(int[] actual, int w, int h, String name) throws Exception {
        String out = System.getProperty("sky.selection.captures");
        if (out != null) {
            BufferedImage image = new BufferedImage(w, h, BufferedImage.TYPE_INT_ARGB);
            image.setRGB(0, 0, w, h, actual, 0, w);
            assertTrue(ImageIO.write(image, "png", Path.of(out).resolve(name + ".png").toFile()));
        }
    }

    private static Path install() throws Exception {
        Path root = RuntimeEnvironment.getApplication().getFilesDir().toPath().toRealPath();
        assertTrue(root.startsWith(Path.of(System.getProperty("java.io.tmpdir")).toRealPath()));
        assertTrue(CartridgeImport.canInstall(root.toFile()));
        assertEquals(CartridgeImport.Result.IMPORTED,
                CartridgeImport.install(root.toFile(), Files.newInputStream(Path.of(System.getProperty("sky.test.image"))),
                        new CartridgeImport.Cancellation(), null));
        return root;
    }

    @Test public void menuOnRealEngineAndTwoAndroidCanvases() throws Exception {
        Path root = install();
        OptionsActivityCheck.Focus.granted = false;
        ActivityController<PlayerActivity> controller = Robolectric.buildActivity(PlayerActivity.class);
        PlayerActivity owner = controller.get();
        Thread engine = getField(owner, "engine");
        try {
            controller.create().start().resume();
            PlayerSurface primary = getField(owner, "primary");
            primary.surfaceChanged(primary.getHolder(), 0, WIDTH, HEIGHT);
            PlayerSaves saves = getField(owner, "saves");
            OptionsActivityCheck.Focus.granted = true;
            owner.onWindowFocusChanged(true);
            await(() -> saves.ready() || owner.isFinishing());
            assertTrue("real engine failed", saves.ready());
            draw(saves, false, WIDTH, HEIGHT, "empty-mono");
            draw(saves, false, WIDTH / 2, HEIGHT / 2, "empty-half");
            PlayerSurface secondary = new PlayerSurface(owner, owner, true);
            FrameLayout host = new FrameLayout(owner);
            host.addView(secondary);
            setField(owner, "secondary", secondary);
            secondary.surfaceChanged(secondary.getHolder(), 0, DETAIL, HEIGHT);
            await(saves::ready);
            draw(saves, false, WIDTH, HEIGHT, "empty-top");
            draw(saves, true, DETAIL, HEIGHT, "empty-bottom");
            controller.pause().resume();
            await(saves::ready);
            assertSame(saves, getField(owner, "saves"));
            assertNull(getField(saves, "bottom"));
            assertEquals(0L, (long) getField(engine, "serial"));
            assertNull(getField(engine, "output"));
            assertTrue(Files.notExists(root.resolve("profiles/local/saves/main")));
            owner.onBackPressed();
            await(owner::isFinishing);
        } finally {
            controller.close();
            engine.join(5000);
            assertFalse(engine.isAlive());
            OptionsActivityCheck.Focus.granted = false;
        }
    }

    private static void press(PlayerActivity owner, int key) {
        long now = SystemClock.uptimeMillis();
        KeyEvent event = new KeyEvent(now, now, KeyEvent.ACTION_DOWN, key, 0, 0, 1, 0, 0,
                InputDevice.SOURCE_GAMEPAD);
        assertTrue(owner.dispatchKeyEvent(event));
        assertTrue(owner.dispatchKeyEvent(KeyEvent.changeAction(event, KeyEvent.ACTION_UP)));
    }

    @Test public void firstNativeLaunchRestoresRhythmAndHandsOffThePauseFont() throws Exception {
        install();
        OptionsActivityCheck.Focus.granted = false;
        ShadowAudioTrack.setMinBufferSize(AudioTrack.ERROR);
        RuntimeEnvironment.getApplication().getSharedPreferences("display", 0).edit()
                .putBoolean("adaptive", false).apply();
        RuntimeEnvironment.getApplication().getSharedPreferences("gameplay", 0).edit()
                .putBoolean("dungeon.realtime", true).apply();
        ActivityController<PlayerActivity> controller = Robolectric.buildActivity(PlayerActivity.class);
        PlayerActivity owner = controller.get();
        Thread engine = getField(owner, "engine");
        try {
            controller.create().start().resume();
            PlayerSurface primary = getField(owner, "primary");
            primary.surfaceChanged(primary.getHolder(), 0, WIDTH, HEIGHT);
            setField(primary, "queued", true);
            assertFalse(owner.adaptive());
            assertTrue((boolean) getField(owner, "realtime"));
            PlayerSaves saves = getField(owner, "saves");
            OptionsActivityCheck.Focus.granted = true;
            owner.onWindowFocusChanged(true);
            await(saves::ready);
            press(owner, KeyEvent.KEYCODE_BUTTON_A);
            await(() -> getField(owner, "saves") == null && (long) getField(engine, "serial") >= 3);
            int[] face = getField(owner, "menuFont");
            assertNotNull(face);
            assertSame(saves.menuFont(), face);
            assertEquals(224 * 13, face.length);
            assertTrue(face[('R' - 32) * 13] > 0);
            SelectionNoticeCheck.verify(getField(owner, "notice"), saves.noticeArt());

            long now = SystemClock.uptimeMillis();
            KeyEvent left = new KeyEvent(now, now, KeyEvent.ACTION_DOWN, KeyEvent.KEYCODE_BUTTON_THUMBL,
                    0, 0, 1, 0, 0, InputDevice.SOURCE_GAMEPAD);
            assertTrue(owner.dispatchKeyEvent(left));
            press(owner, KeyEvent.KEYCODE_BUTTON_THUMBR);
            assertTrue(owner.dispatchKeyEvent(KeyEvent.changeAction(left, KeyEvent.ACTION_UP)));
            press(owner, KeyEvent.KEYCODE_DPAD_UP);
            PlayerOptionsView view = getField(owner, "menu");
            PlayerOptions choice = getField(view, "options");
            assertSame(face, getField(view, "font"));
            assertEquals(PlayerOptions.VISUALS, choice.row);
            press(owner, KeyEvent.KEYCODE_BUTTON_A);
            assertEquals(PlayerVisuals.PACK, choice.art.page);
            assertFalse(choice.art.unavailable);
            assertFalse(choice.art.installed());
            assertEquals(PlayerVisuals.BROWSE, choice.art.row);
            press(owner, KeyEvent.KEYCODE_BUTTON_B);
            assertEquals(PlayerVisuals.OPTIONS, choice.art.page);
            assertSame(view, getField(owner, "menu"));
            press(owner, KeyEvent.KEYCODE_DPAD_UP);
            assertEquals(PlayerOptions.RHYTHM, choice.row);
            assertTrue(choice.realtime);
            assertFalse(choice.adaptive);
            await(() -> getField(engine, "output") == null);
            long paused = getField(engine, "serial");
            press(owner, KeyEvent.KEYCODE_DPAD_LEFT);
            press(owner, KeyEvent.KEYCODE_BUTTON_A);
            await(() -> (long) getField(engine, "serial") >= paused + 3);
            assertFalse(owner.adaptive());
            assertFalse((boolean) getField(owner, "realtime"));
            assertFalse(owner.getSharedPreferences("gameplay", 0).getBoolean("dungeon.realtime", true));
            assertSame(face, getField(owner, "menuFont"));
            assertEquals(0, owner.input().sample());
            assertFalse(owner.isFinishing());
        } finally {
            controller.close();
            engine.join(5000);
            assertFalse(engine.isAlive());
            OptionsActivityCheck.Focus.granted = false;
        }
    }

    private static boolean scheduled(PlayerSavePanel panel) {
        Handler clock = getField(panel, "clock");
        Runnable tick = getField(panel, "tick");
        return clock.hasCallbacks(tick);
    }

    private static void happyPortraits(PlayerSavePanel panel) throws Exception {
        int[] before = raster(panel, WIDTH, HEIGHT);
        panel.onVisibilityAggregated(true);
        Smile pose = getField(panel, "smile");
        assertNotNull(pose);
        assertEquals(552, pose.ms);
        long remaining = (long) getField(panel, "smileDeadline") - SystemClock.uptimeMillis();
        assertTrue(remaining > 0 && remaining <= pose.ms);
        shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(remaining - 1));
        assertFalse((boolean) getField(panel, "smiling"));
        shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(1));
        int[] after = raster(panel, WIDTH, HEIGHT);
        assertTrue((boolean) getField(panel, "smiling"));
        assertFalse(Arrays.equals(before, after));
        int[] expected = before.clone();
        pose.faces.getPixels(expected, pose.y * WIDTH + pose.x, WIDTH,
                0, 0, pose.faces.getWidth(), pose.faces.getHeight());
        assertEquals("portrait escaped the row", -1, Arrays.mismatch(expected, after));
        capture(before, WIDTH, HEIGHT, "neutral");
        capture(after, WIDTH, HEIGHT, "smiles");
        shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(pose.ms * 3L));
        assertArrayEquals(after, raster(panel, WIDTH, HEIGHT));
        panel.onVisibilityAggregated(false);
    }

    private static int[] poses(PlayerSavePanel panel, int width, String name) throws Exception {
        int[] first = raster(panel, width, HEIGHT);
        int[] smallFirst = raster(panel, width / 2, HEIGHT / 2);
        panel.onVisibilityAggregated(true);
        assertTrue(scheduled(panel));
        Sleep animation = getField(panel, "sleep");
        long start = SystemClock.uptimeMillis();
        assertEquals(animation.firstMs, (long) getField(panel, "deadline") - start);
        shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(animation.firstMs - 1));
        assertFalse((boolean) getField(panel, "alternate"));
        shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(1));
        assertTrue((boolean) getField(panel, "alternate"));
        int[] second = raster(panel, width, HEIGHT);
        int[] smallSecond = raster(panel, width / 2, HEIGHT / 2);
        capture(first, width, HEIGHT, name + "-first");
        capture(second, width, HEIGHT, name + "-second");
        // Check the whole second raster against the exact JNI pose. No pixel
        // outside the two beds, including dialogue/menu chrome, may change.
        int left = (width - DETAIL) / 2;
        int[] expected = first.clone();
        animation.alternate.getPixels(expected, SLEEP_Y * width + left, width, 0, 0, DETAIL, SLEEP_HEIGHT);
        assertEquals("wrong region for " + name, -1, Arrays.mismatch(expected, second));
        int a = 0, b = 0, outside = 0, scaled = 0;
        for (int i = 0; i < first.length; i++) {
            if (first[i] == second[i]) continue;
            int x = i % width - left, y = i / width;
            if (y < SLEEP_Y || y >= SLEEP_Y + SLEEP_HEIGHT) outside++;
            else if (x >= 165 && x < 536) a++;
            else if (x >= 550 && x < 930) b++;
            else outside++;
        }
        for (int i = 0; i < smallFirst.length; i++) {
            if (smallFirst[i] == smallSecond[i]) continue;
            int at = (i / (width / 2)) * 2 * width + 2 * (i % (width / 2));
            if (first[at] == second[at] && first[at + 1] == second[at + 1]
                    && first[at + width] == second[at + width] && first[at + width + 1] == second[at + width + 1])
                scaled++;
        }
        System.out.printf("%s alternate_ms=%d/%d left=%d right=%d outside=%d scaled_outside=%d%n",
                name, animation.firstMs, animation.secondMs, a, b, outside, scaled);
        assertTrue("both sprites must move", a > 0 && b > 0);
        assertEquals(0, outside);
        assertEquals("scaled backdrop moved", 0, scaled);
        panel.onVisibilityAggregated(false);
        assertFalse(scheduled(panel));
        shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(animation.secondMs * 3L));
        assertTrue((boolean) getField(panel, "alternate"));
        panel.onVisibilityAggregated(true);
        shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(animation.secondMs));
        assertEquals("first phase was not restored", -1, Arrays.mismatch(first, raster(panel, width, HEIGHT)));
        int[] room = new int[SLEEP_WORDS];
        for (int y = 0; y < SLEEP_HEIGHT; y++)
            System.arraycopy(second, (SLEEP_Y + y) * width + left, room, y * DETAIL, DETAIL);
        return room;
    }

    @Test public void twoNativeSleepPosesFollowOnlyTheVisibleTeam() throws Exception {
        Path root = install();
        EngineResumeGeneration original = SelectionJniCheck.seed(root, Path.of(System.getProperty("sky.test.reference")));
        // A second, intentionally invalid test entry cannot show a team.
        Path slots = root.resolve("profiles/local/saves");
        String first = "g00000000000000000001";
        Path other = Files.createDirectories(slots.resolve("adventure-2").resolve(first));
        Files.createFile(other.getParent().resolve(".slot.lock"));
        Files.write(other.resolve("save.sav"), new byte[131072], StandardOpenOption.CREATE_NEW);
        String metadata = Files.readString(slots.resolve("main").resolve(first).resolve("metadata.json"));
        Files.writeString(other.resolve("metadata.json"), metadata.replace("\"main\"", "\"adventure-2\""),
                StandardOpenOption.CREATE_NEW);
        OptionsActivityCheck.Focus.granted = false;
        ActivityController<PlayerActivity> controller = Robolectric.buildActivity(PlayerActivity.class);
        PlayerActivity owner = controller.get();
        Thread engine = getField(owner, "engine");
        try {
            controller.create().start().resume();
            PlayerSurface primary = getField(owner, "primary");
            primary.surfaceChanged(primary.getHolder(), 0, WIDTH, HEIGHT);
            PlayerSaves saves = getField(owner, "saves");
            PlayerSavePanel top = getField(saves, "top");
            OptionsActivityCheck.Focus.granted = true;
            owner.onWindowFocusChanged(true);
            await(saves::ready);
            assertNull(getField(top, "sleep"));
            happyPortraits(top);
            press(owner, KeyEvent.KEYCODE_BUTTON_R1);
            await(saves::ready);
            int[] mono = poses(top, WIDTH, "sleep-mono");
            press(owner, KeyEvent.KEYCODE_BUTTON_B);
            assertFalse(scheduled(top));
            await(saves::ready);
            assertNull(getField(top, "sleep"));
            PlayerSurface detail = new PlayerSurface(owner, owner, true);
            FrameLayout host = new FrameLayout(owner);
            host.addView(detail);
            setField(owner, "secondary", detail);
            detail.surfaceChanged(detail.getHolder(), 0, DETAIL, HEIGHT);
            await(saves::ready);
            PlayerSavePanel bottom = getField(saves, "bottom");
            assertEquals(-1, Arrays.mismatch(mono, poses(bottom, DETAIL, "sleep-dual")));
            assertFalse(scheduled(top));
            press(owner, KeyEvent.KEYCODE_DPAD_DOWN);
            await(saves::ready);
            assertNull(getField(bottom, "sleep"));
            assertNull(getField(top, "smile"));
            assertFalse(scheduled(bottom));
            press(owner, KeyEvent.KEYCODE_BUTTON_A);
            await(saves::ready);
            assertFalse(scheduled(top) || scheduled(bottom));
            press(owner, KeyEvent.KEYCODE_BUTTON_B);
            await(saves::ready);
            press(owner, KeyEvent.KEYCODE_DPAD_UP);
            await(saves::ready);
            assertTrue(scheduled(bottom));
            owner.onDisplayRemoved(3);
            assertFalse(scheduled(bottom));
            await(saves::ready);
            assertNull(getField(top, "sleep"));
            assertEquals(0L, (long) getField(engine, "serial"));
            assertNull(getField(engine, "output"));
            assertEquals(0, owner.input().sample());
            original.check(true);
        } finally {
            controller.close();
            engine.join(5000);
            assertFalse(engine.isAlive());
            OptionsActivityCheck.Focus.granted = false;
        }
    }

    private static int[] reference(Path root, int frame) throws Exception {
        Path file = root.resolve("target/evidence/frames/" + frame + ".bmp");
        int[] pixels = new int[2 * PlayerFrame.PANEL];
        assertEquals(54 + 4L * pixels.length, Files.size(file));
        ByteBuffer bytes = ByteBuffer.wrap(Files.readAllBytes(file)).order(ByteOrder.LITTLE_ENDIAN);
        assertEquals(54, bytes.getInt(10));
        assertEquals(256, bytes.getInt(18));
        assertEquals(-384, bytes.getInt(22));
        bytes.position(54).asIntBuffer().get(pixels);
        return pixels;
    }

    // Send short physical A presses, without injecting any private state.
    // A native root has the same upper instructions with or without a save.
    // In a resumed game compare both panels, including the blinking cursor.
    private static long advance(PlayerActivity owner, long from, int[] reference, boolean atRoot)
            throws InterruptedException {
        long end = System.nanoTime() + TimeUnit.SECONDS.toNanos(80);
        long previous = from, nextPress = from + 55;
        while (System.nanoTime() < end && previous < from + 3200) {
            assertFalse("early activity exit", owner.isFinishing());
            PlayerFrame frame = owner.feed.acquire(System.nanoTime(), false);
            if (frame != null) {
                try {
                    if (frame.serial > previous) {
                        previous = frame.serial;
                        int high = atRoot ? PlayerFrame.PANEL : 2 * PlayerFrame.PANEL;
                        if (Arrays.mismatch(frame.panels, 0, high, reference, 0, high) < 0)
                            return previous;
                        if (previous >= nextPress) {
                            press(owner, KeyEvent.KEYCODE_BUTTON_A);
                            nextPress = previous + 52;
                        }
                    }
                } finally { owner.feed.release(frame); }
            }
            shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(4));
            Thread.sleep(4);
        }
        throw new AssertionError("guest checkpoint missing after " + (previous - from) + " frames");
    }

    @Test public void selectLabSessionReturnFromNativeMenuThenResumeAndWake() throws Exception {
        Path root = install();
        Path source = Path.of(System.getProperty("sky.test.reference"));
        EngineResumeGeneration original = SelectionJniCheck.seed(root, source);
        int[] controls = reference(source, 1180), resumed = reference(source, 930);
        OptionsActivityCheck.Focus.granted = false;
        ShadowAudioTrack.setMinBufferSize(AudioTrack.ERROR);
        ActivityController<PlayerActivity> controller = Robolectric.buildActivity(PlayerActivity.class);
        PlayerActivity owner = controller.get();
        Thread engine = getField(owner, "engine");
        try {
            controller.create().start().resume();
            PlayerSurface primary = getField(owner, "primary");
            primary.surfaceChanged(primary.getHolder(), 0, WIDTH, HEIGHT);
            // No GL consumer. Keep a pending surface request so that the
            // headless host never tries to submit a frame to a real window.
            setField(primary, "queued", true);
            PlayerSaves first = getField(owner, "saves");
            OptionsActivityCheck.Focus.granted = true;
            owner.onWindowFocusChanged(true);
            await(first::ready);
            draw(first, false, WIDTH, HEIGHT, "saved-mono");
            PlayerSurface other = new PlayerSurface(owner, owner, true);
            FrameLayout host = new FrameLayout(owner);
            host.addView(other);
            setField(owner, "secondary", other);
            other.surfaceChanged(other.getHolder(), 0, DETAIL, HEIGHT);
            await(first::ready);
            draw(first, false, WIDTH, HEIGHT, "saved-top");
            draw(first, true, DETAIL, HEIGHT, "saved-bottom");
            SelectionUpdateCheck.offer(owner);
            await(first::ready);
            draw(first, false, WIDTH, HEIGHT, "update-launcher");
            press(owner, KeyEvent.KEYCODE_BUTTON_START);
            await(first::ready);
            draw(first, false, WIDTH, HEIGHT, "update-options");
            press(owner, KeyEvent.KEYCODE_BUTTON_A);
            await(first::ready);
            assertTrue(first.updateOpen());
            draw(first, false, WIDTH, HEIGHT, "update-offer");
            setField(owner.updates, "percent", 62);
            setField(owner.updates, "phase", PlayerUpdates.Phase.DOWNLOADING);
            owner.updateChanged();
            await(first::ready);
            draw(first, false, WIDTH, HEIGHT, "update-progress");
            press(owner, KeyEvent.KEYCODE_BUTTON_A);
            await(first::ready);
            assertTrue((boolean) getField(owner.updates, "paused"));
            press(owner, KeyEvent.KEYCODE_BUTTON_B);
            await(first::ready);
            assertFalse(first.updateOpen());
            press(owner, KeyEvent.KEYCODE_BUTTON_B);
            await(first::ready);
            assertEquals(0L, (long) getField(engine, "serial"));
            press(owner, KeyEvent.KEYCODE_BUTTON_X);
            await(first::ready);
            draw(first, false, WIDTH, HEIGHT, "saved-manage");
            press(owner, KeyEvent.KEYCODE_BUTTON_A);
            await(first::ready);
            draw(first, false, WIDTH, HEIGHT, "saved-rename");
            for (int i = 0; i < 2; i++) {
                press(owner, KeyEvent.KEYCODE_BUTTON_B);
                await(first::ready);
            }
            owner.onDisplayRemoved(3);
            await(first::ready);
            assertEquals(0L, (long) getField(engine, "serial"));
            original.check(true);
            press(owner, KeyEvent.KEYCODE_BUTTON_A);
            await(() -> getField(owner, "saves") == null);
            long at = advance(owner, 0, controls, true);
            owner.onBackPressed();
            await(() -> owner.isFinishing() || getField(owner, "saves") != null);
            assertFalse("Back from main menu quit the app", owner.isFinishing());
            PlayerSaves second = getField(owner, "saves");
            assertNotSame(first, second);
            await(second::ready);
            original.check(true);
            assertNull(getField(engine, "output"));
            long start = getField(engine, "serial");
            press(owner, KeyEvent.KEYCODE_BUTTON_A);
            await(() -> getField(owner, "saves") == null);
            long resumedAt = advance(owner, start, resumed, false);
            controller.pause();
            await(() -> getField(engine, "output") == null);
            long paused = getField(engine, "serial");
            controller.resume();
            await(() -> (long) getField(engine, "serial") >= paused + 3);
            assertNull(getField(owner, "saves"));
            assertTrue(owner.acceptsTouch(primary));
            owner.onBackPressed();
            await(owner::isFinishing);
            assertNull(getField(owner, "saves"));
            System.out.printf("PASS return at frame %d, resumed image pair after %d, live wake%n",
                    at, resumedAt - start);
        } finally {
            controller.close();
            engine.join(5000);
            assertFalse(engine.isAlive());
            OptionsActivityCheck.Focus.granted = false;
            original.check(true);
        }
    }
}
