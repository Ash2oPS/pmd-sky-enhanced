package org.skyfoundation.player;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import java.awt.image.BufferedImage;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import javax.imageio.ImageIO;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.annotation.Config;
import org.robolectric.annotation.GraphicsMode;

import static org.junit.Assert.*;

/** Host-only Android raster test. No APK, device, activity or system window. */
@RunWith(RobolectricTestRunner.class)
@Config(manifest = Config.NONE, sdk = 35)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
public final class ImportPaintCheck {
    private static final String VERSION = "v0.3.5-local";

    private static BufferedImage render(ImportPaint paint, int state, int percent, int scale) {
        int width = 960 * scale, height = 540 * scale;
        Bitmap bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888);
        Canvas canvas = new Canvas(bitmap);
        canvas.scale(scale, scale);
        paint.draw(canvas, state, percent, VERSION);
        assertEquals(1, canvas.getSaveCount());
        int[] pixels = new int[width * height];
        bitmap.getPixels(pixels, 0, width, 0, 0, width, height);
        bitmap.recycle();
        BufferedImage image = new BufferedImage(width, height, BufferedImage.TYPE_INT_ARGB);
        image.setRGB(0, 0, width, height, pixels, 0, width);
        return image;
    }

    private static void write(Path path, BufferedImage image) throws IOException {
        try (OutputStream out = Files.newOutputStream(path, StandardOpenOption.CREATE_NEW)) {
            assertTrue(ImageIO.write(image, "png", out));
        }
    }

    // Restrict each measurement to a dark region containing exactly one label.
    // The test checks the visible edges rather than the nominal text origins.
    private static int[] bounds(BufferedImage image, int[] area, int scale) {
        int[] box = {image.getWidth(), image.getHeight(), -1, -1};
        for (int y = area[1] * scale; y < area[3] * scale; y++) {
            for (int x = area[0] * scale; x < area[2] * scale; x++) {
                if (((image.getRGB(x, y) >>> 8) & 255) <= 100) continue;
                box[0] = Math.min(box[0], x);
                box[1] = Math.min(box[1], y);
                box[2] = Math.max(box[2], x);
                box[3] = Math.max(box[3], y);
            }
        }
        assertTrue("missing label", box[2] >= box[0] && box[3] >= box[1]);
        return box;
    }

    private static void compare(String name, BufferedImage actual, Path root, Path output)
            throws IOException {
        BufferedImage source = ImageIO.read(root.resolve(name + ".png").toFile());
        int w = source.getWidth(), h = source.getHeight();
        assertEquals(w, actual.getWidth());
        assertEquals(h, actual.getHeight());
        BufferedImage pair = new BufferedImage(w * 2, h, BufferedImage.TYPE_INT_RGB);
        int[] line = new int[w];
        long delta = 0, large = 0, exact = 0;
        for (int y = 0; y < h; y++) {
            source.getRGB(0, y, w, 1, line, 0, w);
            pair.setRGB(0, y, w, 1, line, 0, w);
            for (int x = 0; x < w; x++) {
                int a = line[x], b = actual.getRGB(x, y);
                line[x] = b;
                if (a == b) exact++;
                int peak = 0;
                for (int shift = 0; shift <= 16; shift += 8) {
                    int error = Math.abs(((a >> shift) & 255) - ((b >> shift) & 255));
                    delta += error;
                    peak = Math.max(peak, error);
                }
                if (peak > 32) large++;
            }
            pair.setRGB(w, y, w, 1, line, 0, w);
        }
        write(output.resolve(name + ".png"), actual);
        write(output.resolve(name + "-pair.png"), pair);
        double mean = delta / (3.0 * w * h);
        int shift = 0;
        int[][] labels = {
            {81, 30, 203, 65}, {428, 134, 615, 162}, {426, 168, 880, 230},
            {428, 237, 875, 270}, {840, 497, 943, 523},
            name.endsWith("busy") ? new int[]{810, 280, 880, 311} : new int[]{428, 271, 835, 304}
        };
        for (int[] area : labels) {
            int[] a = bounds(source, area, w / 960);
            int[] b = bounds(actual, area, w / 960);
            for (int i = 0; i < 4; i++) shift = Math.max(shift, Math.abs(a[i] - b[i]));
        }
        System.out.printf("%s pixels=%d exact=%d peak_over_32=%d mean=%.3f max_text_shift=%d%n",
                name, w*h, exact, large, mean, shift);
        assertTrue("label placement", shift <= 3);
        assertTrue("mean channel difference", mean < 3);
        assertTrue("fraction of high-contrast differences", large * 50 < (long) w * h);
    }

    @Test public void approvedStates() throws Exception {
        Path root = Path.of(System.getProperty("sky.reference"));
        Path output = Path.of(System.getProperty("sky.output"));
        ImportPaint paint = new ImportPaint();
        String[] names = {"ready", "busy", "invalid"};
        for (int state = 0; state < names.length; state++) {
            compare(names[state], render(paint, state, 62, 2), root, output);
            compare("small-" + names[state], render(paint, state, 62, 1), root, output);
        }
        write(output.resolve("io.png"), render(paint, 3, 0, 1));
        write(output.resolve("occupied.png"), render(paint, 4, 0, 1));
    }

    @Test public void boundsAndReentry() {
        ImportPaint paint = new ImportPaint();
        for (int percent : new int[]{-1, 0, 1, 62, 100, 101, 0}) {
            BufferedImage image = render(paint, 1, percent, 1);
            assertEquals(percent <= 0 ? 0xff314361 : 0xff80e7d8, image.getRGB(435, 297));
            assertEquals(percent < 100 ? 0xff314361 : 0xff80e7d8, image.getRGB(790, 297));
        }
        assertThrows(IllegalArgumentException.class, () -> render(paint, 5, 0, 1));
    }
}
