package org.skyfoundation.player;

import static org.junit.Assert.*;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.view.SurfaceHolder;
import java.awt.image.BufferedImage;
import java.io.OutputStream;
import java.lang.reflect.Proxy;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.util.Comparator;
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

    private void save(String name, BufferedImage image) throws Exception {
        try (OutputStream out = Files.newOutputStream(output.resolve(name + ".png"),
                StandardOpenOption.CREATE_NEW)) {
            assertTrue(ImageIO.write(image, "png", out));
        }
    }

    private void compare(String name, BufferedImage actual) throws Exception {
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

    private static BufferedImage draw(PlayerOptions options, int[] font) {
        Bitmap bitmap = Bitmap.createBitmap(W, H, Bitmap.Config.ARGB_8888);
        Canvas canvas = new Canvas(bitmap);
        PlayerOptionsView view = new PlayerOptionsView(
                RuntimeEnvironment.getApplication(), null, options, font);
        view.layout(0, 0, W, H);
        view.draw(canvas);
        assertEquals(1, canvas.getSaveCount());
        return pixels(bitmap);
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
        for (int row = 0; row < 4; row++) {
            int y = 198 + row * 112;
            boolean unavailable = row == 3 && !options.adaptive;
            gap = Math.min(gap, margin(image, options.row == row ? sun : white, 166, y, 700, y+96));
            gap = Math.min(gap, margin(image, unavailable ? 0xffa9a9ae : ice,
                    unavailable ? 700 : 764, y, unavailable ? 1144 : 1065, y+96));
        }
        gap = Math.min(gap, margin(image, white, 96, 720, 1144, 803));
        gap = Math.min(gap, margin(image, white, 96, 803, 1144, 878));
        for (int base : new int[]{164, 740}) {
            gap = Math.min(gap, margin(image, ice, base-24, 952, base+48, 1028));
            gap = Math.min(gap, margin(image, white, base+48, 952, base+392, 1028));
        }
        System.out.printf("%s labels=16 margin=%d%n", name, gap);
    }

    private static void verifyLetters(int[] font) throws Exception {
        StringBuilder text = new StringBuilder("Options Enhanced En pause A Appliquer B Annuler "
                + "Adaptatif DS 120 Hz 60 Hz Indisponible Oui Non");
        for (String id : new String[]{"LABELS", "AUDIO", "HELP"}) {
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

    @Test public void actualAndFallback() throws Exception {
        Path base = Path.of(System.getProperty("java.io.tmpdir")).toRealPath();
        Path scratch = Files.createTempDirectory(base, "private-options-");
        PlayerFrame frame = new PlayerFrame();
        int[] font;
        try {
            Path image = Path.of(System.getProperty("sky.image"));
            assertEquals(CartridgeImport.Result.IMPORTED, CartridgeImport.install(scratch.toFile(),
                    Files.newInputStream(image), new CartridgeImport.Cancellation(), null));
            long handle = PlayerActivity.open(scratch.toString(), 1);
            try { font = advance(handle, frame); }
            finally { if (handle > 0) PlayerActivity.close(handle); }
        } finally {
            try (Stream<Path> files = Files.walk(scratch)) {
                for (Path child : files.sorted(Comparator.reverseOrder()).toList()) Files.delete(child);
            }
        }
        BufferedImage upper = upper(frame);
        save("upper", upper);
        String[] cases = {"audio", "display", "rate", "depth", "original", "plus", "ds",
                "60hz", "depth-unavailable", "depth-on"};
        int[] rows = {0, 1, 2, 3, 0, 0, 1, 2, 3, 3};
        BufferedImage gallery = new BufferedImage(2*W, 2*H, BufferedImage.TYPE_INT_ARGB);
        for (int i = 0; i < cases.length; i++) {
            PlayerOptions options = new PlayerOptions(i == 4 ? 0 : i == 5 ? 2 : 1,
                    i != 6 && i != 8, i != 7, i == 9);
            options.row = rows[i];
            for (boolean nativeFace : new boolean[]{true, false}) {
                String name = nativeFace ? cases[i] : "fallback-" + cases[i];
                BufferedImage lower = draw(options, nativeFace ? font : null);
                save(name, lower);
                if (nativeFace && i < 4) {
                    compare(name, lower);
                    save("context-" + name, stack(upper, lower));
                    gallery.getRaster().setRect((i%2)*W, (i/2)*H, lower.getRaster());
                }
                measure(lower, options, name);
            }
        }
        verifyLetters(font);
        save("four-settings", gallery);
    }
}
