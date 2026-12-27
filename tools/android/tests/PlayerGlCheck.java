package org.skyfoundation.player;

import android.opengl.GLES30;
import java.io.BufferedInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.Arrays;

/** Disposable DEX driver. No Activity, SurfaceView, app data or network. */
public final class PlayerGlCheck {
    private static final int[] PHASES = { 0, 32768, 65536 };
    private static final int MAX_PIXELS = 16 * 1024 * 1024;
    private static final char[] HEX = "0123456789abcdef".toCharArray();

    private PlayerGlCheck() { }

    private static void verify(boolean ok) {
        if (!ok) throw new IllegalStateException("Check failed");
    }

    private static int area(int w, int h) {
        verify(w >= 1 && h >= 1 && w <= 16384 && h <= 16384 && w * h <= MAX_PIXELS);
        return w * h;
    }

    private static int lerp(int a, int b, int q) {
        return (int) Math.round(a + (b - (double) a) * (q / 65536.0));
    }

    private static int[] reference(int width, int height, int[] atlas, int aw,
            int[] c, int count, int q) {
        int[] out = new int[area(width, height)];
        Arrays.fill(out, 0xff000000);
        for (int i = 0; i < count * 10; i += 10) {
            int left = lerp(c[i + 4], c[i + 6], q);
            int top = lerp(c[i + 5], c[i + 7], q);
            int right = (int) Math.min((long) left + c[i + 8], width);
            int bottom = (int) Math.min((long) top + c[i + 9], height);
            for (int y = Math.max(0, top); y < bottom; y++) {
                int v = c[i + 1] + (int) ((y - top + 0.5) * c[i + 3] / c[i + 9]);
                for (int x = Math.max(0, left); x < right; x++) {
                    int u = c[i] + (int) ((x - left + 0.5) * c[i + 2] / c[i + 8]);
                    int pixel = atlas[v * aw + u];
                    if ((pixel >>> 24) == 255) out[y * width + x] = pixel;
                }
            }
        }
        return out;
    }

    private static String hex(byte[] digest) {
        StringBuilder s = new StringBuilder(64);
        for (byte b : digest) s.append(HEX[(b >>> 4) & 15]).append(HEX[b & 15]);
        return s.toString();
    }

    // Verify every component before releasing any digest. OpenGL row 0 is bottom.
    private static String readback(int w, int h, int[] expected) throws NoSuchAlgorithmException {
        ByteBuffer data = ByteBuffer.allocateDirect(w * h * 4);
        GLES30.glReadPixels(0, 0, w, h, GLES30.GL_RGBA, GLES30.GL_UNSIGNED_BYTE, data);
        verify(GLES30.glGetError() == GLES30.GL_NO_ERROR);
        byte[] row = new byte[4 * w];
        MessageDigest sha = MessageDigest.getInstance("SHA-256");
        for (int y = 0; y < h; y++) {
            data.position((h - 1 - y) * 4 * w);
            data.get(row);
            sha.update(row);
            for (int x = 0; x < w; x++) {
                int i = x * 4;
                int actual = ((row[i + 3] & 255) << 24) | ((row[i] & 255) << 16)
                        | ((row[i + 1] & 255) << 8) | (row[i + 2] & 255);
                if (actual != expected[y * w + x]) throw new IllegalStateException("RGBA mismatch");
            }
        }
        return hex(sha.digest());
    }

    private static String[] run(PlayerGl gl, int w, int h, int[] atlas, int aw, int ah,
            int[] commands, int count) throws NoSuchAlgorithmException {
        gl.upload(atlas, aw, ah);
        String[] result = new String[PHASES.length];
        for (int i = 0; i < PHASES.length; i++) {
            gl.draw(commands, count, PHASES[i]);
            result[i] = readback(w, h, reference(w, h, atlas, aw, commands, count, PHASES[i]));
        }
        return result;
    }

    private static int[] read(InputStream input, int length) throws IOException {
        int[] words = new int[length];
        for (int i = 0; i < length; i++) {
            int a = input.read(), b = input.read(), c = input.read(), d = input.read();
            if ((a | b | c | d) < 0) throw new IOException("Short input");
            words[i] = a | (b << 8) | (c << 16) | (d << 24);
        }
        return words;
    }

    private static void compare(String[] args) throws IOException, NoSuchAlgorithmException {
        verify(args.length == 6 && "compare".equals(args[0]));
        int w = Integer.parseInt(args[1]), h = Integer.parseInt(args[2]);
        int aw = Integer.parseInt(args[3]), ah = Integer.parseInt(args[4]);
        int count = Integer.parseInt(args[5]);
        area(w, h);
        verify(count >= 0 && count <= 256);
        InputStream input = new BufferedInputStream(System.in, 65536);
        int[] atlas = read(input, area(aw, ah));
        int[] commands = read(input, count * 10);
        verify(input.read() == -1);
        for (int value : atlas) verify((value >>> 24) == 0 || (value >>> 24) == 255);
        String[] digests;
        try (PlayerGl gl = PlayerGl.pbuffer(w, h)) {
            digests = run(gl, w, h, atlas, aw, ah, commands, count);
        }
        for (String s : digests) System.out.println(s);
    }

    private static int[] pattern() {
        int[] atlas = new int[8 * 6 + 31];
        for (int i = 0; i < atlas.length; i++) {
            int value = ((i * 193 + 8) & 255) << 16 | ((i * 17 + 97) & 255) << 8 | ((i * 79 + 9) & 255);
            atlas[i] = value | (i % 5 == 3 ? 0 : 0xff000000);
        }
        return atlas;
    }

    private static int[] batch() {
        return new int[] {
            0,0,8,6, 1,1,1,1, 24,18,
            1,1,4,3, -5,-3,15,9, 12,9,
            0,0,8,6, 12,9,-3,0, 12,9,
            4,3,4,3, 22,14,24,16, 8,6,
            3,1,1,1, Integer.MIN_VALUE,1,Integer.MAX_VALUE,4, 2,2,
            1,0,1,1, 0,0,3,-3, 2,2,
            0,0,8,6, 17,3,13,7, 4,3,
            0,0,1,1, 0,0,0,0, 1,1,
            7,5,1,1, 0,0,0,0, 1,1,
            3,0,1,1, 0,0,0,0, 1,1
        };
    }

    private static void rejected(Runnable op) {
        try {
            op.run();
            throw new AssertionError("Invalid input accepted");
        } catch (IllegalArgumentException | IllegalStateException expected) {
            // Expected and checked below by drawing once more.
        }
    }

    private static void sibling(final PlayerGl primary) throws InterruptedException {
        final Throwable[] error = new Throwable[1];
        Thread thread = new Thread(() -> {
            try {
                rejected(primary::close);
                rejected(() -> primary.resize(2, 2));
                try (PlayerGl second = PlayerGl.pbuffer(9, 7)) {
                    run(second, 9, 7, pattern(), 8, 6, batch(), 10);
                }
            } catch (Throwable failure) {
                error[0] = failure;
            }
        });
        thread.start();
        thread.join();
        if (error[0] != null) throw new IllegalStateException("Sibling display failed", error[0]);
    }

    private static void selfTest() throws NoSuchAlgorithmException, InterruptedException {
        int w = 27, h = 21;
        int[] atlas = pattern(), commands = batch();
        rejected(() -> PlayerGl.pbuffer(0, 1));
        PlayerGl renderer = PlayerGl.pbuffer(w, h);
        try (PlayerGl gl = renderer) {
            String[] first = run(gl, w, h, atlas, 8, 6, commands, 10);
            verify(!first[0].equals(first[1]) && !first[1].equals(first[2]));
            // The early shader preparation must preserve the main program,
            // the uploaded rectangle texture and the image already drawn.
            gl.warmRelief();
            gl.warmRelief();
            verify(first[2].equals(readback(w, h, reference(w, h, atlas, 8, commands, 10, 65536))));
            gl.draw(commands, 10, 65536);
            verify(first[2].equals(readback(w, h, reference(w, h, atlas, 8, commands, 10, 65536))));
            for (int i = 0; i < PHASES.length; i++)
                System.out.println("rgba_" + PHASES[i] + "=" + first[i]);
            rejected(() -> PlayerGl.pbuffer(3, 3));
            rejected(() -> gl.resize(0, 2));
            rejected(() -> gl.upload(atlas, 8, 16));
            rejected(() -> gl.upload(null, 8, 6));
            rejected(() -> gl.draw(commands, 257, 0));
            rejected(() -> gl.draw(commands, 11, 0));
            rejected(() -> gl.draw(commands, 1, -1));
            rejected(() -> gl.draw(commands, 1, 65537));
            int[] bad = commands.clone();
            bad[10] = Integer.MAX_VALUE;
            rejected(() -> gl.draw(bad, 2, 0));
            bad[10] = 1;
            bad[18]++;
            rejected(() -> gl.draw(bad, 2, 0));
            // An invalid second rectangle must leave the complete image intact.
            verify(first[2].equals(readback(w, h, reference(w, h, atlas, 8, commands, 10, 65536))));
            gl.resize(8, 8);
            gl.resize(w, h);
            sibling(gl);
            verify(Arrays.equals(first, run(gl, w, h, atlas, 8, 6, commands, 10)));
            atlas[47] ^= 0x00ffffff;
            verify(!first[0].equals(run(gl, w, h, atlas, 8, 6, commands, 10)[0]));
            int[] many = new int[2560 + 1];
            for (int i = 0; i < 256; i++) {
                int[] rect = { i % 4, (i / 4) % 3, 1, 1, i % w, i % h, i % h, i % w, 2, 2 };
                System.arraycopy(rect, 0, many, 10 * i, 10);
            }
            run(gl, w, h, atlas, 4, 3, many, 256);
            run(gl, w, h, atlas, 8, 6, commands, 0);
        }
        renderer.close();
        rejected(() -> renderer.draw(commands, 1, 0));
        rejected(renderer::warmRelief);
        try (PlayerGl gl = PlayerGl.pbuffer(13, 9)) {
            run(gl, 13, 9, pattern(), 8, 6, commands, 10);
        }
        System.out.println("PASS windows=0 phases=3 rectangles=256 owners=2");
    }

    public static void main(String[] args) throws Exception {
        if (args.length == 0) {
            selfTest();
        } else {
            try {
                compare(args);
            } catch (Exception failure) {
                throw new IllegalStateException("Input or pixel verification failed");
            }
        }
    }
}
