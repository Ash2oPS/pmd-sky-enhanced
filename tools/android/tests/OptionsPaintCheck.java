package org.skyfoundation.player;

import static org.junit.Assert.*;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.view.SurfaceHolder;
import android.widget.FrameLayout;
import java.awt.image.BufferedImage;
import java.io.OutputStream;
import java.lang.reflect.Proxy;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.util.Comparator;
import java.util.concurrent.FutureTask;
import java.util.concurrent.TimeUnit;
import java.util.stream.Stream;
import javax.imageio.ImageIO;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.RuntimeEnvironment;
import org.robolectric.annotation.Config;
import org.robolectric.annotation.GraphicsMode;

/** Run actual production painters without opening an Activity or a window. */
@RunWith(RobolectricTestRunner.class)
@Config(manifest = Config.NONE, sdk = 35, qualifiers = "w1240dp-h1080dp-mdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
public final class OptionsPaintCheck {
    private static final int STEP = 1180;
    private static final int W = 1240, H = 1080;
    private final Path output = Path.of(System.getProperty("sky.destination"));

    void save(String name, BufferedImage image) throws Exception {
        try (OutputStream out = Files.newOutputStream(output.resolve(name + ".png"),
                StandardOpenOption.CREATE_NEW)) {
            assertTrue(ImageIO.write(image, "png", out));
        }
    }

    void compare(String name, BufferedImage actual) throws Exception {
        String root = System.getProperty("sky.approved");
        if (root == null) return;
        BufferedImage reference = ImageIO.read(Path.of(root, name + ".png").toFile());
        assertNotNull(reference);
        assertEquals(W, reference.getWidth());
        assertEquals(H, reference.getHeight());
        BufferedImage pair = new BufferedImage(2 * W, H, BufferedImage.TYPE_INT_ARGB);
        int[] row = new int[2 * W];
        long changed = 0;
        for (int y = 0; y < H; ++y) {
            reference.getRGB(0, y, W, 1, row, 0, W);
            actual.getRGB(0, y, W, 1, row, W, W);
            for (int x = 0; x < W; ++x) if (row[x] != row[W+x]) ++changed;
            pair.setRGB(0, y, 2 * W, 1, row, 0, 2 * W);
        }
        save(name + "-pair", pair);
        System.out.println("approved=" + name + " pixels=" + W * H + " changed=" + changed);
        assertEquals("approved option rendering " + name, 0, changed);
    }

    private static BufferedImage pixels(Bitmap bitmap) {
        int w = bitmap.getWidth(), h = bitmap.getHeight();
        int[] words = new int[w*h];
        bitmap.getPixels(words, 0, w, 0, 0, w, h);
        BufferedImage result = new BufferedImage(w, h, BufferedImage.TYPE_INT_ARGB);
        result.setRGB(0, 0, w, h, words, 0, w);
        bitmap.recycle();
        return result;
    }

    private static BufferedImage upper(PlayerFrame frame) {
        // Only replace the display destination. PlayerBlitter, projection,
        // texture upload and draw are the production Canvas path.
        Bitmap bitmap = Bitmap.createBitmap(1920, H, Bitmap.Config.ARGB_8888);
        Canvas canvas = new Canvas(bitmap);
        SurfaceHolder holder = (SurfaceHolder) Proxy.newProxyInstance(
                SurfaceHolder.class.getClassLoader(), new Class<?>[]{SurfaceHolder.class},
                (proxy, method, args) -> {
                    switch (method.getName()) {
                        case "lockHardwareCanvas": return canvas;
                        case "unlockCanvasAndPost": assertSame(canvas, args[0]); return null;
                        default: throw new AssertionError(method.getName());
                    }
                });
        PlayerBlitter blitter = new PlayerBlitter(new PlayerCanvas(holder));
        assertEquals(1, blitter.draw(frame, new PlayerLayout(1920, H, false), true, true, frame.due));
        return pixels(bitmap);
    }

    private static int[] commands() throws Exception {
        Path path = Path.of(System.getProperty("sky.commands"));
        assertTrue(Files.size(path) < 65536);
        int[] keys = new int[STEP + 1];
        for (String line : Files.readString(path).trim().split("\\s+")) {
            String[] parts = line.split(",");
            assertEquals(3, parts.length);
            int begin = Integer.parseInt(parts[0]), end = Integer.parseInt(parts[1]);
            assertTrue(begin >= 1 && end >= begin && end <= STEP);
            for (int i = begin; i <= end; i++) keys[i] |= Integer.parseInt(parts[2]);
        }
        return keys;
    }

    private static void verifyFrame(PlayerFrame frame) throws Exception {
        Path path = Path.of(System.getProperty("sky.references")).resolve(STEP + ".bmp");
        assertEquals(54L + frame.panels.length * 4L, Files.size(path));
        ByteBuffer data = ByteBuffer.wrap(Files.readAllBytes(path)).order(ByteOrder.LITTLE_ENDIAN);
        assertTrue(data.getInt(10) == 54 && data.getInt(18) == 256 && data.getInt(22) == -384);
        for (int i = 0; i < frame.panels.length; ++i) {
            if (data.getInt(54 + 4*i) != frame.panels[i]) throw new AssertionError("frame mismatch " + i);
        }
    }

    private static int[] advance(long id, PlayerFrame frame) throws Exception {
        assertTrue(id > 0);
        int[] keys = commands();
        int[] font = null;
        short[] sink = new short[2048];
        assertTrue(PlayerActivity.poll(id, 0) > 0);
        for (int i = 1; i <= STEP; i++) {
            long now = (i * 560190000000000L + 33513981) / 33513982;
            int plan = PlayerActivity.poll(id, now);
            assertTrue(plan >= 0 && (plan & 3) == 1);
            frame.recycle();
            int flags = PlayerFrame.EXTEND | PlayerFrame.READ_WINDOWS | PlayerFrame.LOWER_MAP;
            int n = PlayerActivity.frame(id, keys[i], -1, -1, 1920, H, flags, frame.panels, sink,
                    frame.atlas, frame.commands, frame.map, frame.data);
            assertTrue(n >= 0 && n <= sink.length / 2);
            frame.finish(1, i, 0, 1920, H);
            if (font == null && frame.data[42] != 0) {
                font = frame.font.clone();
                System.out.println("first font at step " + i);
            }
        }
        assertNotNull("missing in-game face", font);
        assertTrue(font[('A' - 32) * 13] > 0);
        verifyFrame(frame);
        return font;
    }

    static BufferedImage draw(PlayerOptions options, int[] font) {
        Bitmap bitmap = Bitmap.createBitmap(W, H, Bitmap.Config.ARGB_8888);
        Canvas canvas = new Canvas(bitmap);
        PlayerOptionsView view = new PlayerOptionsView(
                RuntimeEnvironment.getApplication(), null, options, font);
        view.layout(0, 0, W, H);
        view.draw(canvas);
        assertEquals(1, canvas.getSaveCount());
        return pixels(bitmap);
    }

    // Replace only the drawing timestamp. Use Android's real child traversal
    // so the exit test fails if removal drops the disappearing view.
    private static final class TimedHost extends FrameLayout {
        long time;
        TimedHost() { super(RuntimeEnvironment.getApplication()); }
        @Override public long getDrawingTime() { return time; }
    }

    private void transitions(PlayerOptions options, int[] font) throws Exception {
        TimedHost host = new TimedHost();
        PlayerOptionsView view = new PlayerOptionsView(host.getContext(), null, options, font);
        host.addView(view,-1,-1);
        host.layout(0,0,W,H);
        view.layout(0,0,W,H);
        for (boolean open : new boolean[]{true,false}) {
            long start = open ? 1000 : 1500;
            int duration = open ? 95 : 85;
            view.transition(open);
            view.getAnimation().setStartTime(start);
            if (!open) {
                host.removeView(view);
                assertEquals(0,host.getChildCount());
            }
            int previous = open ? -1 : 256;
            for (int delta : new int[]{0,duration/2,duration}) {
                host.time = start + delta;
                Bitmap bitmap = Bitmap.createBitmap(W,H,Bitmap.Config.ARGB_8888);
                host.draw(new Canvas(bitmap));
                int alpha = bitmap.getPixel(110,590) >>> 24;
                assertTrue("non-monotonic menu opacity",open ? alpha > previous : alpha < previous);
                previous = alpha;
                if (delta == duration/2) save(open ? "opening" : "closing",pixels(bitmap));
                else bitmap.recycle();
            }
            assertEquals(open ? 255 : 0,previous);
        }
    }

    // Open the second entry by pad and by touch, returning with B each time.
    // Request relief and a wider output midway, keeping the same lower panel.
    private void adventure(long id, PlayerFrame initial) throws Exception {
        PlayerLayout view = new PlayerLayout(W, H, false);
        PlayerBoard board = new PlayerBoard(), interrupted = new PlayerBoard();
        Bitmap bitmap = Bitmap.createBitmap(W, H, Bitmap.Config.ARGB_8888);
        Canvas canvas = new Canvas(bitmap);
        PlayerFrame next = new PlayerFrame();
        short[] sink = new short[2048];
        int[] before = new int[W * H], after = new int[W * H];
        int retiring = 0, touch = -1, erased = 0;
        boolean changing = false;
        for (int i = STEP; i <= 1470; i++) {
            PlayerFrame f = i == STEP ? initial : next;
            if (i > STEP) {
                f.recycle();
                long now = (i * 560190000000000L + 33513981) / 33513982;
                int plan = PlayerActivity.poll(id, now);
                assertTrue(plan >= 0 && (plan & 3) == 1);
                int keys = i >= 1251 && i <= 1254 ? 128 : i >= 1279 && i <= 1282 ? 1 :
                        (i >= 1334 && i <= 1337 || i >= 1442 && i <= 1446) ? 2 : 0;
                int width = i < 1370 ? 1920 : 2560;
                int flags = PlayerFrame.EXTEND | PlayerFrame.READ_WINDOWS | PlayerFrame.LOWER_MAP;
                if (i >= 1370) flags |= PlayerFrame.RELIEF;
                if (i == 1388) {
                    touch = board.hit(370, 296);
                    assertEquals(57 | 38 << 8, touch);
                }
                boolean down = i >= 1388 && i <= 1392;
                int n = PlayerActivity.frame(id, keys, down ? touch & 255 : -1,
                        down ? touch >>> 8 : -1, width, H, flags, f.panels, sink,
                        f.atlas, f.commands, f.map, f.data);
                assertTrue(n >= 0 && n <= sink.length / 2);
                f.finish(1, i, 0, width, H);
            }
            if (f.data[41] == 0 && !changing) {
                bitmap.getPixels(before, 0, W, 0, 0, W, H);
                assertEquals(PlayerBoard.NATIVE, board.select(f, false));
                ++f.epoch;
                assertEquals(PlayerBoard.NATIVE, board.select(f, true));
                --f.epoch;
                for (int pos : new int[]{0, 256 * 10 + 16, 256 * 144 + 16}) {
                    f.panels[PlayerFrame.PANEL + pos] ^= 1;
                    assertEquals(PlayerBoard.NATIVE, board.select(f, true));
                    f.panels[PlayerFrame.PANEL + pos] ^= 1;
                }
            }
            int mode = board.select(f, true);
            assertEquals("adventure panel dropped at " + i, PlayerBoard.START, mode);
            if (i == 1279 || i == 1280) {
                assertEquals(mode, interrupted.select(f, true));
                interrupted.draw(canvas, f, view, mode);
                if (i == 1279) interrupted.posted(f, mode, view);
                // Simulate a failed submission with no posted() at 1280.
            } else if (i == 1281) {
                assertEquals(PlayerBoard.NATIVE, interrupted.select(f, true));
            }
            board.draw(canvas, f, view, mode);
            board.posted(f, mode, view);
            assertEquals(1, canvas.getSaveCount());
            assertEquals(PlayerBoard.SWITCH, board.hit(900, 50));
            changing = f.data[41] == 0;
            if (changing) {
                ++retiring;
                assertEquals(-1, board.hit(370, 296));
                assertEquals(-1, board.hit(1020, 1020));
                bitmap.getPixels(after, 0, W, 0, 0, W, H);
                if (verifyList(f, before, after)) ++erased;
            } else {
                assertEquals(57 | 38 << 8, board.hit(370, 296));
                assertEquals(PlayerBoard.KEY | 1, board.hit(1020, 1020));
            }
        }
        assertEquals(57, retiring);
        assertEquals(42, erased);
        System.out.println("adventure transitions=" + retiring + " erased=" + erased);
        bitmap.recycle();
    }

    private static boolean verifyList(PlayerFrame f, int[] before, int[] after) {
        // The larger of the two lists is 120 x 64. No other visible element
        // should move, including the French description and all shortcuts.
        for (int i = 0; i < after.length; i++) {
            if (before[i] == after[i]) continue;
            if (i % W < 125 || i % W >= 725 || i / W < 146 || i / W >= 466)
                fail("change outside list at " + i);
        }
        // Check a common interior at the list scale until it disappears.
        // The underlying scene must then be visible at its own scale.
        boolean erased = f.panels[PlayerFrame.PANEL + 11 * 256 + 16] != 0xfff7fff7;
        for (int y = 16; y < 48; ++y) {
            for (int x = 16; x < 104; ++x) {
                int u = erased ? 108 + 4 * x : 125 + 5 * (x - 8);
                int v = erased ? 146 + 4 * y : 146 + 5 * (y - 8);
                assertEquals(f.panels[PlayerFrame.PANEL + 256 * y + x], after[v * W + u]);
            }
        }
        return erased;
    }

    private static BufferedImage stack(BufferedImage top, BufferedImage bottom) {
        BufferedImage result = new BufferedImage(top.getWidth(), 2*H, BufferedImage.TYPE_INT_ARGB);
        result.getRaster().setRect(0, 0, top.getRaster());
        result.getRaster().setRect((top.getWidth() - W)/2, H, bottom.getRaster());
        return result;
    }

    // Measure visible glyphs inside the actual frames, including a separate
    // bound on each side of the cursor and around the two action shortcuts.
    private static int margin(BufferedImage img, int color, int left, int top, int right, int bottom) {
        int gap = Integer.MAX_VALUE;
        for (int y = top; y < bottom; y++) {
            for (int x = left; x < right; x++) {
                if (img.getRGB(x, y) != color) continue;
                gap = Math.min(gap, Math.min(Math.min(x-left, right-1-x), Math.min(y-top, bottom-1-y)));
            }
        }
        assertTrue("empty or clipped label at " + left + "," + top, gap > 0 && gap < Integer.MAX_VALUE);
        return gap;
    }

    private static void measure(BufferedImage image, PlayerOptions options, String name) {
        final int white = 0xffffffff, sun = 0xffffd64a, ice = 0xff00e7e7;
        int gap = margin(image, sun, 96, 36, 825, 108);
        gap = Math.min(gap, margin(image, ice, 825, 36, 1144, 108));
        for (int row = 0; row < 6; row++) {
            int y = 188 + row * 76;
            boolean unavailable = row == 3 && !options.adaptive;
            gap = Math.min(gap, margin(image, options.row == row ? sun : white, 166, y, 699, y+70));
            gap = Math.min(gap, margin(image, unavailable ? 0xffa9a9ae : ice,
                    unavailable ? 700 : 729, y, unavailable ? 1144 : 1100, y+70));
        }
        gap = Math.min(gap, margin(image, white, 96, 720, 1144, 803));
        gap = Math.min(gap, margin(image, white, 96, 803, 1144, 878));
        for (int base : new int[]{164, 740}) {
            gap = Math.min(gap, margin(image, ice, base-24, 952, base+48, 1028));
            gap = Math.min(gap, margin(image, white, base+48, 952, base+392, 1028));
        }
        System.out.printf("%s labels=20 margin=%d%n", name, gap);
    }

    private static void verifyLetters(int[] font) throws Exception {
        StringBuilder text = new StringBuilder("Options Enhanced En pause A Appliquer B Annuler "
                + "Adaptatif DS 120 Hz 60 Hz Indisponible Oui Non Tour par tour Temps réel");
        text.append("Visuels Pokémon SpriteCollab 64 % Crédits CC BY-NC 4.0 X .skypack .skysource");
        for (String id : new String[]{"LABELS", "AUDIO", "HELP", "PORTRAITS"}) {
            java.lang.reflect.Field field = PlayerOptionsPaint.class.getDeclaredField(id);
            field.setAccessible(true);
            for (Object value : (Object[]) field.get(null)) {
                if (value instanceof String[]) {
                    for (String line : (String[]) value) text.append(line);
                } else text.append((String) value);
            }
        }
        int[] letters = text.chars().distinct().toArray();
        for (int c : letters) {
            int start = (c - 32) * 13, width = font[start];
            assertTrue("unavailable glyph " + c, width > 0 && width <= 16);
            int ink = 0;
            for (int j = 1; j <= 12; j++) ink |= font[start + j] & ((1 << width)-1);
            assertTrue("empty glyph " + c, c == ' ' || ink != 0);
        }
        System.out.println("distinct characters=" + letters.length);
    }

    // A real JNI session on Windows. The UI can request snapshots and change
    // preferences from a different thread while the machine is parked.
    private static void packBridge(Path root) throws Exception {
        Path art = Files.createDirectory(root.resolve("art"));
        ByteBuffer file = ByteBuffer.allocate(12 + 6408).order(ByteOrder.LITTLE_ENDIAN);
        file.put("SKYFACE1".getBytes(java.nio.charset.StandardCharsets.US_ASCII))
                .putInt(1).putShort((short) 1).putShort((short) 1)
                .put((byte) 0).put((byte) 3).putShort((short) 0).putInt(0xff00ccff);
        Files.write(art.resolve("faces.sky"), file.array(), StandardOpenOption.CREATE_NEW);
        Files.writeString(art.resolve("faces.sky.credits.txt"), "SKYFACE1\nEssai synthétique\n",
                StandardOpenOption.CREATE_NEW);
        for (int expected : new int[]{2, 1, 0}) {
            long handle = PlayerActivity.open(root.toString(), 1);
            assertTrue(handle > 0);
            try {
                FutureTask<Void> task = new FutureTask<>(() -> {
                    int[] state = new int[8];
                    assertTrue(PlayerActivity.visuals(handle, 0, 0, new int[7], null) < 0);
                    assertEquals(0, PlayerActivity.visuals(handle, 0, 0, state, null));
                    assertEquals(1, state[2]);
                    assertEquals(0, state[3]);
                    assertEquals(expected, state[4]);
                    assertEquals(0, state[5]);
                    assertEquals(1, PlayerActivity.visuals(handle, 1, 0, state, null));
                    assertTrue(PlayerActivity.visuals(handle, 6, 4, state, null) < 0);
                    assertTrue(PlayerActivity.visuals(handle, 7, 0, state, new char[63]) < 0);
                    char[] credit = new char[64];
                    int size = PlayerActivity.visuals(handle, 7, 2, state, credit);
                    assertEquals("Essai synthétique", new String(credit, 0, size));
                    PlayerVisuals draft = new PlayerVisuals();
                    draft.attach(handle, PlayerActivity::visuals);
                    draft.press(true);
                    assertEquals(PlayerVisuals.PORTRAITS, draft.row);
                    if (expected > 0) {
                        draft.move(0, -1);
                        draft.press(true);
                        while (draft.watching() && !Thread.currentThread().isInterrupted()) {
                            Thread.sleep(5);
                            draft.poll();
                        }
                        assertEquals(PlayerVisuals.OPTIONS, draft.page);
                        assertEquals(0, PlayerActivity.visuals(handle, 0, 0, state, null));
                        assertEquals(expected - 1, state[4]);
                    }
                    return null;
                });
                Thread worker = new Thread(task, "PackStatusCheck");
                worker.setDaemon(true);
                worker.start();
                try { task.get(10, TimeUnit.SECONDS); }
                finally { task.cancel(true); }
            } finally { PlayerActivity.close(handle); }
            assertTrue(PlayerActivity.visuals(handle, 0, 0, new int[8], null) < 0);
            assertArrayEquals(file.array(), Files.readAllBytes(art.resolve("faces.sky")));
        }
        System.out.println("JNI pack status, credits, stale handle and three launches OK");
    }

    @Test public void actualAndFallback() throws Exception {
        Path base = Path.of(System.getProperty("java.io.tmpdir")).toRealPath();
        Path scratch = Files.createTempDirectory(base, "private-options-");
        PlayerFrame frame = new PlayerFrame();
        int[] font;
        try {
            Path image = Path.of(System.getProperty("sky.image"));
            assertEquals(CartridgeImport.Result.IMPORTED, CartridgeImport.install(scratch.toFile(),
                    Files.newInputStream(image), new CartridgeImport.Cancellation(), null));
            long handle = PlayerActivity.openMenu(scratch.toString(), 1);
            try {
                assertTrue(handle > 0);
                int[] menu = new int[PlayerSaves.CAPACITY];
                assertEquals(PlayerSaves.STAY, PlayerActivity.choose(handle, PlayerSaves.DRAW,
                        0, 0, null, false, 60, menu));
                assertEquals(PlayerSaves.PLAY, PlayerActivity.choose(handle, PlayerSaves.CONFIRM,
                        0, 0, null, false, 60, menu));
                font = PlayerSaves.readFont(menu);
                assertNotNull("missing font on first DS launch", font);
                assertArrayEquals("cartridge and active fonts differ", font, advance(handle, frame));
                adventure(handle, frame);
            }
            finally { if (handle > 0) PlayerActivity.close(handle); }
            packBridge(scratch);
            if (System.getenv("SKY_CREDIT_FIXTURE") != null) {
                installedArtists(scratch, font, Path.of(System.getenv("SKY_CREDIT_FIXTURE")));
            }
        } finally {
            try (Stream<Path> files = Files.walk(scratch)) {
                for (Path child : files.sorted(Comparator.reverseOrder()).toList()) Files.delete(child);
            }
        }
        BufferedImage upper = upper(frame);
        save("upper", upper);
        String[] cases = {"audio", "display", "rate", "depth", "original", "plus", "ds",
                "60hz", "depth-unavailable", "depth-on", "tour-par-tour", "temps-reel", "ds-realtime"};
        int[] rows = {0, 1, 2, 3, 0, 0, 1, 2, 3, 3, 4, 4, 4};
        BufferedImage gallery = new BufferedImage(2*W, 3*H, BufferedImage.TYPE_INT_ARGB);
        for (int i = 0; i < cases.length; i++) {
            PlayerOptions options = new PlayerOptions(i == 4 ? 0 : i == 5 ? 2 : 1,
                    i != 6 && i != 8 && i != 12, i != 7, i >= 9, i >= 11);
            options.row = rows[i];
            for (boolean nativeFace : new boolean[]{true, false}) {
                String name = nativeFace ? cases[i] : "fallback-" + cases[i];
                BufferedImage lower = draw(options, nativeFace ? font : null);
                save(name, lower);
                if (nativeFace && (i < 4 || i == 10 || i == 11)) {
                    if (i == 11) transitions(options, font);
                    save("context-" + name, stack(upper, lower));
                    int slot = i < 4 ? i : i - 6;
                    gallery.getRaster().setRect((slot%2)*W, (slot/2)*H, lower.getRaster());
                }
                measure(lower, options, name);
            }
        }
        verifyLetters(font);
        save("settings", gallery);
        packPages(font, upper);
    }

    // Both reports come from PackCreditsCheck --fixture. Exercise the actual
    // JNI reader, paging and painter with the local game's font.
    private void installedArtists(Path scratch, int[] font, Path fixture) throws Exception {
        Path root = Files.createDirectory(scratch.resolve("artists"));
        for (String file : new String[]{"game.nds", "game.sha256"}) {
            Files.createLink(root.resolve(file), scratch.resolve("cartridge").resolve(file));
        }
        Path art = Files.createDirectory(root.resolve("art"));
        for (String group : new String[]{"faces", "motions"}) {
            for (String ext : new String[]{".sky", ".sky.credits.txt"}) {
                Files.copy(fixture.resolve(group).resolve(group + ext), art.resolve(group + ext));
            }
        }
        Files.writeString(art.resolve("team.tsv"), "1\t656\t543\n2\t745\t547\n",
                StandardOpenOption.CREATE_NEW);
        long handle = PlayerActivity.open(root.toString(), 1);
        assertTrue(handle > 0);
        try {
            PlayerOptions options = new PlayerOptions(1, true, true, true, false);
            PlayerVisuals book = options.art;
            book.attach(handle, PlayerActivity::visuals);
            assertTrue(book.hasFaces() && book.hasSprites());
            book.press(true);
            book.move(-1, 0);
            assertEquals(PlayerVisuals.AUTHORS, book.row);
            save("artists-access", draw(options, font));
            book.press(true);
            java.util.Set<String> names = new java.util.HashSet<>();
            int pages = 0;
            while (book.page == PlayerVisuals.CREDITS) {
                assertEquals(5 * pages, book.first);
                for (String line : book.lines) {
                    assertFalse(line.contains("@") || line.contains("private-") || line.contains("\t"));
                    names.add(line);
                }
                save("artists-" + pages++, draw(options, font));
                book.press(true);
            }
            assertTrue(pages > 1);
            assertEquals(PlayerVisuals.PACK, book.page);
            for (String name : new String[]{"Alice", "Bob", "Éclat", "Iris", "Mia", "月",
                    "Sans nom publié (2)"}) assertTrue(names.contains(name));
            for (String name : new String[]{"Injected", "Unused", "Unselected", "Archived"})
                assertFalse(names.contains(name));
            System.out.println("Verified contributor names, two packs, pages=" + pages);
        } finally {
            PlayerActivity.close(handle);
        }
    }

    // Keep actual activity geometry and painter. Only the manager snapshot
    // is controlled, including its otherwise transient progress percentage.
    private void packPages(int[] font, BufferedImage upper) throws Exception {
        int[] sample = new int[8];
        PlayerOptions options = new PlayerOptions(1, true, true, true, false);
        PlayerVisuals art = options.art;
        art.attach(1, (id, command, arg, out, text) -> {
            System.arraycopy(sample, 0, out, 0, sample.length);
            if (command == PlayerVisuals.CREDIT) {
                String line = arg == 0 ? "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW" : "Test " + arg;
                line.getChars(0, line.length(), text, 0);
                return line.length();
            }
            return 0;
        });
        options.row = PlayerOptions.VISUALS;
        for (String name : new String[]{"options", "new", "busy", "done",
                "offline", "paused", "verification", "invalid", "credits", "credits-next"}) {
            switch (name) {
                case "new":
                    art.press(true);
                    art.classic();
                    break;
                case "busy":
                    sample[0] = PlayerVisuals.DOWNLOADING;
                    sample[1] = 64;
                    art.opened(true);
                    break;
                case "done":
                    sample[0] = PlayerVisuals.INSTALLED;
                    sample[2] = sample[3] = 1;
                    art.poll();
                    art.move(0, 1);
                    break;
                case "offline":
                    sample[0] = PlayerVisuals.INTERRUPTED;
                    art.opened(true);
                    break;
                case "paused": sample[0] = PlayerVisuals.PAUSED; art.poll(); break;
                case "verification": sample[0] = PlayerVisuals.VERIFYING; art.poll(); break;
                case "invalid": sample[0] = PlayerVisuals.INVALID; art.poll(); break;
                case "credits":
                    sample[6] = 6;
                    art.poll();
                    art.move(1, 0);
                    art.press(true);
                    assertEquals(PlayerVisuals.CREDITS, art.page);
                    break;
                case "credits-next": art.move(0, 1); assertEquals(5, art.first); break;
                default: break;
            }
            for (boolean nativeFace : new boolean[]{true, false}) {
                BufferedImage lower = draw(options, nativeFace ? font : null);
                String key = nativeFace ? name : "fallback-" + name;
                save(key, lower);
                if (name.equals("options")) measure(lower, options, key);
                if (nativeFace && (name.equals("options") || name.equals("new")
                        || name.equals("busy") || name.equals("done"))) {
                    compare(name, lower);
                    save("context-" + name, stack(upper, lower));
                }
            }
        }
    }
}
