package org.skyfoundation.player;

import static org.junit.Assert.*;
import static org.robolectric.util.ReflectionHelpers.getField;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import java.awt.image.BufferedImage;
import java.nio.file.Path;
import java.util.Arrays;
import javax.imageio.ImageIO;

/** Drive the real Android overlay through simulated publication events.
 * The art is the actual PLAY handoff, never a new font or a mock bitmap. */
final class SelectionNoticeCheck {
    private static final int W = 960, H = 540;
    private final PlayerNotice view;
    private final int[] background = new int[W * H];

    private SelectionNoticeCheck(PlayerNotice view) throws Exception {
        this.view = view;
        String path = System.getProperty("sky.selection.frame");
        if (path == null) Arrays.fill(background, 0xff131720);
        else {
            BufferedImage input = ImageIO.read(Path.of(path).toFile());
            assertEquals(W, input.getWidth());
            assertEquals(H, input.getHeight());
            input.getRGB(0, 0, W, H, background, 0, W);
        }
        view.layout(0, 0, W, H);
    }

    private int[] render(long time, String name) throws Exception {
        Bitmap frame = Bitmap.createBitmap(W, H, Bitmap.Config.ARGB_8888);
        frame.setPixels(background, 0, W, 0, 0, W, H);
        view.drawAt(new Canvas(frame), time);
        int[] actual = new int[background.length];
        frame.getPixels(actual, 0, W, 0, 0, W, H);
        frame.recycle();
        int changes = 0;
        for (int i = 0; i < actual.length; i++) {
            if (actual[i] == background[i]) continue;
            int x = i % W, y = i / W;
            assertTrue("escaped notification area", x >= 733 && x < 943 && y >= 11 && y < 74);
            changes++;
        }
        if (name != null) {
            assertTrue("missing notice", changes > 2000);
            String dir = System.getProperty("sky.selection.captures");
            if (dir != null) {
                BufferedImage image = new BufferedImage(W, H, BufferedImage.TYPE_INT_ARGB);
                image.setRGB(0, 0, W, H, actual, 0, W);
                assertTrue(ImageIO.write(image, "png", Path.of(dir).resolve(name + ".png").toFile()));
            }
        }
        return actual;
    }

    static void verify(PlayerNotice view, PlayerNotice.Art art) throws Exception {
        assertNotNull(art);
        assertSame(art, getField(view, "art"));
        assertFalse(view.isClickable() || view.isFocusable());
        SelectionNoticeCheck test = new SelectionNoticeCheck(view);
        assertArrayEquals(test.background, test.render(0, null));
        view.showAt(PlayerNotice.SAVING, 0);
        int[] opening = test.render(60, "notice-opening");
        int[] writing = test.render(115, "notice-writing");
        assertFalse(Arrays.equals(opening, writing));
        assertArrayEquals(writing, test.render(8000, null));
        view.showAt(PlayerNotice.SAVED, 8010);
        int[] saved = test.render(8010, "notice-saved");
        assertFalse(Arrays.equals(saved, writing));
        int[] fading = test.render(9165, "notice-closing");
        assertFalse(Arrays.equals(fading, saved));
        assertArrayEquals(test.background, test.render(9240, null));
        view.showAt(PlayerNotice.SAVING, 10000);
        view.showAt(PlayerNotice.SAVED, 10001);
        assertArrayEquals(writing, test.render(10639, null));
        assertArrayEquals(saved, test.render(10640, null));
        view.showAt(PlayerNotice.FAILED, 11000);
        int[] error = test.render(11115, "notice-failed");
        assertFalse(Arrays.equals(error, saved) || Arrays.equals(error, writing));
        assertArrayEquals(error, test.render(13999, null));
        assertArrayEquals(test.background, test.render(14150, null));
        view.showAt(PlayerNotice.SAVING, 15000);
        view.clear();
        assertArrayEquals(test.background, test.render(15800, null));
    }
}
