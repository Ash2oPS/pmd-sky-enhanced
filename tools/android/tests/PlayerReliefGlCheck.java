package org.skyfoundation.player;

import android.opengl.GLES30;
import java.nio.ByteBuffer;
import java.util.Arrays;

/** Synthetic GLES readback. No window, cartridge or game state. */
public final class PlayerReliefGlCheck {
    private static final int WIDTH = 320, HEIGHT = 180, STRIDE = PlayerFrame.RELIEF_WIDTH;
    private static final int HUD = 16 + 640 * STRIDE + 8;
    private static final int FADE = 16 + 649 * STRIDE + 10;

    private static int[] packet() {
        int[] words = new int[PlayerFrame.RELIEF_QUADS + 2 * PlayerFrame.RELIEF_WORDS];
        words[0] = 0x524c4631;
        words[1] = words[2] = words[7] = 1;
        // Black floor at zero elevation. A translucent ally rim near the
        // corner would lose its colour under both the vignette and blur.
        for (int y = 0; y < 320; y++)
            Arrays.fill(words, 16 + STRIDE * y, 16 + STRIDE * y + 424, 0x20000000);
        for (int y = 0; y < 12; y++)
            Arrays.fill(words, 16 + STRIDE * y + 448, 16 + STRIDE * y + 460, 0xa656e5f4);
        float[] geometry = {
                0, 0, 424, 320, 0, 0, 0, 0, -1, 0, 0, 0,
                112, 105, 0, 0, -6, -6, 6, 6, 2, 448, 0, 0
        };
        for (int i = 0; i < geometry.length; i++)
            words[PlayerFrame.RELIEF_QUADS + i] = Float.floatToRawIntBits(geometry[i]);
        return words;
    }

    private static void pixel(ByteBuffer rgba, int x, int y, int rgb, int tolerance) {
        int offset = 4 * ((HEIGHT - 1 - y) * WIDTH + x);
        for (int c = 0; c < 3; c++) {
            int actual = rgba.get(offset + c) & 255;
            int expected = (rgb >>> (16 - 8 * c)) & 255;
            if (Math.abs(actual - expected) > tolerance)
                throw new AssertionError("Unexpected relief colour at " + x + "," + y);
        }
    }

    public static void main(String[] args) {
        int[] words = packet();
        PlayerCamera camera = new PlayerCamera();
        camera.project(words, PlayerFrame.ONE);
        ByteBuffer rgba = ByteBuffer.allocateDirect(WIDTH * HEIGHT * 4);
        try (PlayerGl gl = PlayerGl.pbuffer(WIDTH, HEIGHT)) {
            for (int map = 0; map < 2; map++) {
                words[8] = map;
                for (int fade : new int[]{0, 0xff001000, 0x00ff1000, 0}) {
                    words[FADE] = fade;
                    words[HUD] = fade == 0 ? 0xff667788 : 0;
                    if (!gl.relief(words, words.length, PlayerFrame.ONE, true, null, 0, camera))
                        throw new AssertionError("Relief rejected");
                    GLES30.glReadPixels(0, 0, WIDTH, HEIGHT, GLES30.GL_RGBA, GLES30.GL_UNSIGNED_BYTE, rgba);
                    if (GLES30.glGetError() != GLES30.GL_NO_ERROR) throw new AssertionError("Readback");
                    if (fade == 0) {
                        pixel(rgba, 5, 4, 0x667788, 0);
                        pixel(rgba, 64, 36, 0x38959f, 1);
                    } else {
                        int target = fade < 0 ? 0 : 0xffffff;
                        for (int y = 0; y < HEIGHT; y++)
                            for (int x = 0; x < WIDTH; x++) pixel(rgba, x, y, target, 0);
                    }
                }
            }
        }
        System.out.println("PASS relief lenses=2 frames=8 fades=black,white rim=ok hud=ok");
    }
}
