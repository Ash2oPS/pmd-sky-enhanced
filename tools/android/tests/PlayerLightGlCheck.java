package org.skyfoundation.player;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.IntBuffer;
import java.util.Arrays;
import java.util.HashSet;
import java.util.Set;

import static android.opengl.GLES30.*;

/** Optional GLES 3 pbuffer check. Synthetic data only, no window or game files. */
public final class PlayerLightGlCheck {
    private static final int W = PlayerLightLayer.WIDTH, H = PlayerLightLayer.HEIGHT;
    private static final int STRIDE = PlayerFrame.RELIEF_WIDTH, ROWS = PlayerFrame.RELIEF_HEIGHT;
    private static final int INDEX = PlayerLightLayer.INDEX;
    private final PlayerLightLayer layer = new PlayerLightLayer(null);
    private final int[] words = new int[16 + STRIDE * ROWS];
    private final IntBuffer staging = buffer(STRIDE * ROWS);
    private final IntBuffer pixels = buffer(W * H);
    private final int[] values = new int[1];
    private int triangle;

    private static IntBuffer buffer(int n) {
        return ByteBuffer.allocateDirect(n * 4).order(ByteOrder.LITTLE_ENDIAN).asIntBuffer();
    }

    private void terrain() {
        words[3] = 172;
        words[4] = 160;
        for (int y = 0; y < H; ++y) {
            for (int x = 0; x < W; ++x) {
                int at = 16 + y * STRIDE + x;
                words[at] = 0x20607090 + ((x ^ y) & 31) * 0x010101;
                // Eight fully hidden columns. The rest is floor, far from a basin.
                words[at + H * STRIDE] = x < 8 ? 0x800100 : 0x7e0100;
            }
        }
        staging.put(words, 16, STRIDE * ROWS);
        staging.flip();
        glGenTextures(1, values, 0);
        PlayerReliefGl.texture(GL_TEXTURE0, values[0], GL_NEAREST);
        glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, STRIDE, ROWS, 0, GL_RGBA, GL_UNSIGNED_BYTE, staging);
        glGenVertexArrays(1, values, 0);
        triangle = values[0];
    }

    private int[] capture(int step) {
        words[7] = step;
        glBindFramebuffer(GL_FRAMEBUFFER, 0);
        layer.prepare(words, staging, triangle);
        glGetIntegerv(GL_FRAMEBUFFER_BINDING, values, 0);
        if (values[0] == 0) throw new AssertionError("No field for profile " + words[INDEX]);
        pixels.clear();
        glReadPixels(0, 0, W, H, GL_RGBA, GL_UNSIGNED_BYTE, pixels);
        if (glGetError() != GL_NO_ERROR) throw new AssertionError("Light field readback");
        int[] data = new int[W * H];
        pixels.get(data);
        for (int i = 0; i < data.length; i++) {
            if (i % W < 8 ? data[i] != 0 : data[i] >>> 24 != 255)
                throw new AssertionError("Visibility mismatch for " + words[INDEX] + " at " + i);
        }
        return data;
    }

    // A host harness may also supply a fresh, isolated GLES context.
    static void run() {
        PlayerLightGlCheck t = new PlayerLightGlCheck();
        t.terrain();
        Set<Integer> distinct = new HashSet<>();
        for (int i = 1; i <= PlayerLightShaders.COUNT; ++i) {
            t.words[INDEX] = i;
            t.words[INDEX + 1] = Float.floatToIntBits(i == 37 ? 1f : .25f);
            t.words[INDEX + 4] = (i * 13) % 360;
            int[] first = t.capture(141);
            int[] second = t.capture(231);
            if (!Arrays.equals(first, t.capture(141))) throw new AssertionError("Drift at " + i);
            if (PlayerLightShaders.frozen(i) && !Arrays.equals(first, second))
                throw new AssertionError("Stopped clock advanced at " + i);
            distinct.add(Arrays.hashCode(first));
        }
        if (distinct.size() != PlayerLightShaders.COUNT)
            throw new AssertionError("Only " + distinct.size() + " distinct fields");
        System.out.println("PASS light fields=" + distinct.size() + " veil=ok clock=ok");
    }

    public static void main(String[] args) {
        try (PlayerGl gl = PlayerGl.pbuffer(W, H)) {
            gl.warmRelief();
            run();
        }
    }
}
