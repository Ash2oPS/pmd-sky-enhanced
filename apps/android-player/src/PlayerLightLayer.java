package org.skyfoundation.player;

import android.util.Log;
import java.nio.IntBuffer;
import static android.opengl.GLES30.*;

/**
 * Shade each native terrain texel once per game update. The two projection
 * phases, normal maps and upright cards reuse the same 424 x 320 field.
 * All objects and bindings below belong to the primary GL thread.
 */
final class PlayerLightLayer {
    static final int WIDTH = 424, HEIGHT = 320;
    static final int INDEX = 16 + 649 * PlayerFrame.RELIEF_WIDTH + 11;
    private static final int LIMIT = 4;
    // The packet counter is one-based and wraps in sky_relief::batch.
    private static final int STEP_CYCLE = 3600000;
    private static final String TAG = "SkyPlayer";

    private static final class Paint {
        final int index, id, frame, site, cue, entry;
        float entering;

        Paint(int index, int id) {
            this.index = index;
            this.id = id;
            glUseProgram(id);
            glUniform1i(glGetUniformLocation(id, "atlas"), 0);
            glUniform1i(glGetUniformLocation(id, "grain"), 3);
            frame = glGetUniformLocation(id, "frame");
            site = glGetUniformLocation(id, "site");
            cue = glGetUniformLocation(id, "cue");
            entry = glGetUniformLocation(id, "entry");
        }
    }

    private final Paint[] cache = new Paint[LIMIT];
    private final boolean[] refused = new boolean[PlayerLightShaders.COUNT + 1];
    private PlayerLightCompiler compiler;
    private int framebuffer, bearing = -1;
    private int index, pending, acquired;
    private boolean disabled, ready, distances;
    private float dx, dy, blend;

    PlayerLightLayer(PlayerLightCompiler compiler) {
        this.compiler = compiler;
    }

    // Only called on a packet accepted by PlayerFrame.validRelief.
    static int profile(int[] words) {
        int kind = words[12];
        int i = words[INDEX];
        if ((kind != 0 && kind != 2 && kind != 4) || i < 1 || i > PlayerLightShaders.COUNT)
            return 0;
        int weather = words[INDEX + 3], bearing = words[INDEX + 4];
        float depth = Float.intBitsToFloat(words[INDEX + 1]);
        float stage = Float.intBitsToFloat(words[INDEX + 2]);
        return weather >= 0 && weather <= 7 && bearing >= 0 && bearing < 360
                && depth >= 0 && depth <= 1 && stage >= 0 && stage <= 1 ? i : 0;
    }

    // Only the active program participates in ordinary draws. A short LRU
    // covers revisits, temporary bonus rooms and repeated floor themes.
    private Paint acquire(int i) {
        for (int n = 0; n < LIMIT; n++) {
            Paint entry = cache[n];
            if (entry == null) break;
            if (entry.index == i) {
                if (n != 0) {
                    System.arraycopy(cache, 0, cache, 1, n);
                    cache[0] = entry;
                }
                return entry;
            }
        }
        int id = compiler != null ? compiler.take(i) : PlayerLightCompiler.UNAVAILABLE;
        if (id == 0) {
            pending = index;
            return null;
        }
        if (id == PlayerLightCompiler.FAILED) {
            refused[i] = true;
            return null;
        }
        if (id == PlayerLightCompiler.UNAVAILABLE) {
            compiler = null;
            // Pbuffers and devices without binary support compile on demand.
            id = PlayerReliefGl.program(PlayerLightShaders.VERTEX, PlayerLightShaders.fragment(i));
        }
        Paint entry;
        try {
            entry = new Paint(i, id);
        } catch (RuntimeException | Error failure) {
            glDeleteProgram(id);
            throw failure;
        }
        if (cache[LIMIT - 1] != null) glDeleteProgram(cache[LIMIT - 1].id);
        System.arraycopy(cache, 0, cache, 1, LIMIT - 1);
        cache[0] = entry;
        return entry;
    }

    private void allocate(IntBuffer staging) {
        int[] names = new int[3];
        glGenTextures(2, names, 0);
        glGenFramebuffers(1, names, 2);
        if (names[0] == 0 || names[1] == 0 || names[2] == 0)
            throw new IllegalStateException("Cannot allocate the dungeon light field");
        int noise = names[0], field = names[1];
        framebuffer = names[2];
        PlayerReliefGl.texture(GL_TEXTURE3, noise, GL_LINEAR);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_REPEAT);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_REPEAT);
        int size = PlayerLightNoise.SIDE;
        PlayerLightNoise.fill(staging);
        glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, size, size, 0, GL_RGBA, GL_UNSIGNED_BYTE, staging);
        PlayerReliefGl.texture(GL_TEXTURE2, field, GL_NEAREST);
        glTexStorage2D(GL_TEXTURE_2D, 1, GL_RGBA8, WIDTH, HEIGHT);
        glBindFramebuffer(GL_FRAMEBUFFER, framebuffer);
        glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, field, 0);
        if (glCheckFramebufferStatus(GL_FRAMEBUFFER) != GL_FRAMEBUFFER_COMPLETE || glGetError() != GL_NO_ERROR)
            throw new IllegalStateException("Cannot attach the dungeon light field");
    }

    // Called after the corresponding atlas upload, never on a repeated phase.
    void prepare(int[] words, IntBuffer staging, int fullscreen) {
        int i = profile(words);
        distances = (words[12] & 1) == 0 && words[INDEX] != 0;
        ready = false;
        if (i != index) {
            index = i;
            pending = acquired = 0;
            blend = 0f;
        }
        int key = PlayerLightShaders.programKey(i);
        if (i == 0 || disabled || refused[key]) return;
        if (glGetError() != GL_NO_ERROR)
            throw new IllegalStateException("Cannot light a failed relief upload");
        try {
            Paint paint = acquire(key);
            if (framebuffer == 0 && !refused[key]) {
                try {
                    allocate(staging);
                } catch (RuntimeException | OutOfMemoryError failure) {
                    disabled = true;
                    throw failure;
                }
            }
            if (paint == null) return;
            int step = words[7];
            if (pending == i) {
                pending = 0;
                acquired = step;
            }
            blend = entryWeight(acquired, step);
            if (blend >= 1f) acquired = 0;
            if (bearing != words[INDEX + 4]) {
                bearing = words[INDEX + 4];
                double radians = Math.toRadians(bearing);
                dx = (float) Math.cos(radians);
                dy = (float) Math.sin(radians);
            }
            float seconds = PlayerLightShaders.frozen(i) ? 0f : step / 60f;
            glBindFramebuffer(GL_FRAMEBUFFER, framebuffer);
            glViewport(0, 0, WIDTH, HEIGHT);
            glDisable(GL_DEPTH_TEST);
            glBindVertexArray(fullscreen);
            glUseProgram(paint.id);
            if (paint.entering != 1f - blend) {
                paint.entering = 1f - blend;
                glUniform1f(paint.entry, paint.entering);
            }
            glUniform4f(paint.frame, words[3] - 84, words[4] - 80, words[12],
                    PlayerLightShaders.materialTime(i, seconds));
            glUniform4f(paint.site, words[14] * .5f, words[12] == 2 ? 192 : words[15] * .5f, dx, dy);
            glUniform4f(paint.cue, seconds, Float.intBitsToFloat(words[INDEX + 1]),
                    Float.intBitsToFloat(words[INDEX + 2]), words[INDEX + 3]);
            glDrawArrays(GL_TRIANGLES, 0, 3);
            if (glGetError() != GL_NO_ERROR) throw new IllegalStateException("Dungeon light pass failed");
            ready = true;
        } catch (RuntimeException | OutOfMemoryError failure) {
            refused[key] = true;
            Log.w(TAG, "Unlit relief for light profile " + i, failure);
            for (int n = 0; n < 16 && glGetError() != GL_NO_ERROR; ++n) { }
        }
    }

    static float entryWeight(int acquired, int step) {
        if (acquired == 0) return 1f;
        int age = step - acquired;
        if (age < 0) age += STEP_CYCLE;
        return age < 0 || age >= 7 ? 1f : (age + 1) * .125f;
    }

    // Negative mode means the metadata contains distances but the shader is
    // not yet available. Never show a stale field or interpret it as lamps.
    void bind(int uniform) {
        glUniform4f(uniform, dx, dy, ready ? 1f : distances ? -1f : 0f, blend);
    }

    float seconds(int step) {
        return PlayerLightShaders.materialTime(index, step / 60f);
    }
}
