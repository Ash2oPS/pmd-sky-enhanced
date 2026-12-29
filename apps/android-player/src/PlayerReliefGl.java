package org.skyfoundation.player;

import android.util.Log;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.IntBuffer;

import static android.opengl.GLES30.*;

/** Optional passes on PlayerGl's render thread. No GL names cross contexts. */
final class PlayerReliefGl {
    private static final int HEADER = 16;
    private static final int WIDTH = PlayerFrame.RELIEF_WIDTH, HEIGHT = PlayerFrame.RELIEF_HEIGHT;
    private static final int QUADS = PlayerFrame.RELIEF_QUADS;
    private static final int LIMIT = PlayerFrame.RELIEF_LIMIT, WORDS = PlayerFrame.RELIEF_WORDS;
    private static final int[] DISCARD_DEPTH = { GL_DEPTH_ATTACHMENT };

    private final PlayerLightLayer light;
    private IntBuffer staging;
    private static final int SKY = HEADER + 649 * WIDTH + 3;
    private static final class World {
        final int id, frame, scroll, lean, extensions, climate, study;

        World(String fragment) {
            id = program(PlayerReliefShaders.WORLD_VERTEX, fragment);
            frame = uniform(id, "frame");
            scroll = uniform(id, "scroll");
            lean = uniform(id, "lean");
            extensions = uniform(id, "extensions");
            climate = uniform(id, "climate");
            study = field(id);
            int error = glGetError();
            if (error != GL_NO_ERROR)
                throw new IllegalStateException("World setup error 0x" + Integer.toHexString(error));
        }
    }

    private final World[] patterns = new World[PlayerReliefShaders.PATTERNS];
    private World general, world;
    private int lens, lensNoMap, uploadedLens, lensStudy, noMapStudy;
    private int scenery, camera, motion, bounds, sceneryClimate, sceneryStudy;
    private int summit, summitFrame, summitScroll, summitClimate, summitStudy;
    private int sceneryLean, summitLean;
    private int atlas, scene, instances, geometry, strips, cards, fullscreen, framebuffer, depth;
    private int allocated, uploaded, terrain;
    private boolean failed;
    private boolean sceneryFailed;
    private boolean summitFailed;

    PlayerReliefGl() {
        this(null);
    }

    PlayerReliefGl(PlayerLightCompiler compiler) {
        light = new PlayerLightLayer(compiler);
    }

    private static int field(int program) {
        glUniform1i(uniform(program, "lightMap"), 2);
        return uniform(program, "study");
    }

    /** A later phase reuses the GPU upload. No borrowed frame survives the call. */
    boolean draw(int[] words, int used, int width, int height, int phaseQ16,
            boolean fresh, PlayerCamera view) {
        if (failed) return false;
        int scale = Math.min(width / 16, height / 9);
        if (scale < 1 || phaseQ16 < 0 || phaseQ16 > 65536 || !PlayerFrame.validRelief(words, used)) {
            uploaded = terrain = 0;
            return false;
        }
        try {
            if (staging == null) setup();
            if (painted(words[12]) && !prepareScenery()) return false;
            if ((words[12] == 2 || words[12] == 3) && !prepareSummit()) return false;
            glActiveTexture(GL_TEXTURE0);
            glBindTexture(GL_TEXTURE_2D, atlas);
            int count = words[1] + words[2];
            glDisable(GL_BLEND);
            if (fresh || uploaded != count || terrain != words[1]) {
                upload(words, count);
                light.prepare(words, staging, fullscreen);
            }
            glClearColor(0, 0, 0, 1);
            drawWorld(words, phaseQ16, Math.min(scale, 120), view);
            drawLens(width, height, scale);
        } catch (RuntimeException | OutOfMemoryError failure) {
            failed = true;
            Log.w("SkyPlayer", "Relief unavailable on this surface", failure);
        } finally {
            // PlayerGl rebinds its program, atlas and array buffer before drawing or swapping.
            glBindFramebuffer(GL_FRAMEBUFFER, 0);
            glViewport(0, 0, width, height);
            glBindVertexArray(0);
            glDisable(GL_DEPTH_TEST);
            glDisable(GL_BLEND);
            glClearColor(0, 0, 0, 1);
            glActiveTexture(GL_TEXTURE0);
        }
        int error = glGetError();
        if (error != GL_NO_ERROR) {
            if (!failed) Log.w("SkyPlayer", "Relief GLES error 0x" + Integer.toHexString(error));
            failed = true;
            // Consume outstanding errors from these passes before the ordinary 2D fallback.
            for (int i = 0; i < 16 && glGetError() != GL_NO_ERROR; i++) { }
        }
        if (failed) staging = null;
        return !failed;
    }

    // Compile the optional painted-map pass on first use. A shader refusal
    // here must not take away dungeon relief on the same EGL surface.
    private boolean prepareScenery() {
        if (sceneryFailed) return false;
        if (scenery != 0) return true;
        try {
            scenery = program(PlayerSceneryShaders.VERTEX, PlayerSceneryShaders.FRAGMENT);
            camera = uniform(scenery, "frame");
            motion = uniform(scenery, "scroll");
            sceneryLean = uniform(scenery, "lean");
            bounds = uniform(scenery, "bounds");
            sceneryClimate = uniform(scenery, "climate");
            sceneryStudy = field(scenery);
            return true;
        } catch (RuntimeException failure) {
            Log.w("SkyPlayer", "Scenery shader unavailable", failure);
            sceneryFailed = true;
            for (int i = 0; i < 16 && glGetError() != GL_NO_ERROR; i++) { }
            return false;
        }
    }

    private boolean prepareSummit() {
        if (summitFailed) return false;
        if (summit != 0) return true;
        try {
            summit = program(PlayerSummitShaders.VERTEX, PlayerSummitShaders.FRAGMENT);
            summitFrame = uniform(summit, "frame");
            summitScroll = uniform(summit, "scroll");
            summitLean = uniform(summit, "lean");
            summitClimate = uniform(summit, "climate");
            summitStudy = field(summit);
            return true;
        } catch (RuntimeException failure) {
            Log.w("SkyPlayer", "Summit shader unavailable", failure);
            summitFailed = true;
            for (int i = 0; i < 16 && glGetError() != GL_NO_ERROR; i++) { }
            return false;
        }
    }

    private static int shader(int kind, String source, int[] status) {
        int id = glCreateShader(kind);
        if (id == 0) throw new IllegalStateException("Cannot create relief shader");
        try {
            glShaderSource(id, source);
            glCompileShader(id);
            glGetShaderiv(id, GL_COMPILE_STATUS, status, 0);
            if (status[0] == 0) throw new IllegalStateException(glGetShaderInfoLog(id));
            return id;
        } catch (RuntimeException | Error failure) {
            glDeleteShader(id);
            throw failure;
        }
    }

    static int program(String vertex, String fragment) {
        return program(vertex, fragment, false);
    }

    static int program(String vertex, String fragment, boolean export) {
        int[] status = new int[1];
        int id = glCreateProgram();
        if (id == 0) throw new IllegalStateException("Cannot create relief program");
        int vs = 0, fs = 0;
        try {
            vs = shader(GL_VERTEX_SHADER, vertex, status);
            fs = shader(GL_FRAGMENT_SHADER, fragment, status);
            glAttachShader(id, vs);
            glAttachShader(id, fs);
            if (export) glProgramParameteri(id, GL_PROGRAM_BINARY_RETRIEVABLE_HINT, GL_TRUE);
            glLinkProgram(id);
            glGetProgramiv(id, GL_LINK_STATUS, status, 0);
            if (status[0] == 0) throw new IllegalStateException(glGetProgramInfoLog(id));
            if (!export) {
                glUseProgram(id);
                glUniform1i(uniform(id, "atlas"), 0);
            }
            return id;
        } catch (RuntimeException | Error failure) {
            glDeleteProgram(id);
            throw failure;
        } finally {
            if (vs != 0) glDeleteShader(vs);
            if (fs != 0) glDeleteShader(fs);
        }
    }

    private static int uniform(int program, String name) {
        int location = glGetUniformLocation(program, name);
        if (location < 0) throw new IllegalStateException("Missing relief uniform " + name);
        return location;
    }

    static void texture(int unit, int name, int filter) {
        glActiveTexture(unit);
        glBindTexture(GL_TEXTURE_2D, name);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, filter);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, filter);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
    }

    private static int lensProgram(String fragment) {
        int id = program(PlayerReliefShaders.LENS_VERTEX, fragment);
        glUniform1i(uniform(id, "scene"), 1);
        int error = glGetError();
        if (error != GL_NO_ERROR)
            throw new IllegalStateException("Lens setup error 0x" + Integer.toHexString(error));
        return id;
    }

    // Only programs and their uniforms. Do not bind vertex arrays, buffers
    // or textures here. The first dungeon still allocates its own surfaces.
    void preparePrograms() {
        if (lens != 0) return;
        general = new World(PlayerReliefShaders.WORLD_FRAGMENT);
        for (int i = 0; i < patterns.length; ++i) {
            try {
                patterns[i] = new World(PlayerReliefShaders.specialize(i));
            } catch (RuntimeException failure) {
                patterns[i] = general;
                Log.w("SkyPlayer", "Using standard lighting for pattern " + i, failure);
                for (int n = 0; n < 16 && glGetError() != GL_NO_ERROR; ++n) { }
            }
        }
        lens = lensProgram(PlayerReliefShaders.LENS_FRAGMENT);
        lensStudy = uniform(lens, "study");
        try {
            lensNoMap = lensProgram(PlayerReliefShaders.LENS_NO_MAP_FRAGMENT);
            noMapStudy = uniform(lensNoMap, "study");
        } catch (RuntimeException failure) {
            lensNoMap = lens;
            Log.w("SkyPlayer", "Using the standard lens for all scenes", failure);
            for (int i = 0; i < 16 && glGetError() != GL_NO_ERROR; i++) { }
        }
    }

    private void setup() {
        preparePrograms();
        int[] names = new int[9];
        glGenTextures(2, names, 0);
        glGenBuffers(1, names, 2);
        glGenVertexArrays(4, names, 3);
        glGenFramebuffers(1, names, 7);
        glGenRenderbuffers(1, names, 8);
        for (int name : names)
            if (name == 0) throw new IllegalStateException("Cannot allocate relief GL objects");
        atlas = names[0];
        scene = names[1];
        instances = names[2];
        geometry = names[3];
        cards = names[4];
        fullscreen = names[5];
        strips = names[6];
        framebuffer = names[7];
        depth = names[8];
        texture(GL_TEXTURE0, atlas, GL_NEAREST);
        glTexStorage2D(GL_TEXTURE_2D, 1, GL_RGBA8, WIDTH, HEIGHT);
        texture(GL_TEXTURE1, scene, GL_LINEAR);
        glBindBuffer(GL_ARRAY_BUFFER, instances);
        glBufferData(GL_ARRAY_BUFFER, LIMIT * WORDS * 4, null, GL_STREAM_DRAW);
        attributes(geometry, 0, false);
        attributes(strips, 0, true);
        staging = ByteBuffer.allocateDirect(Math.max(WIDTH * HEIGHT, LIMIT * WORDS) * 4)
                .order(ByteOrder.LITTLE_ENDIAN).asIntBuffer();
    }

    // Three layouts share one buffer. Only the painted strips are unsigned integers.
    private static void attributes(int vao, int first, boolean packed) {
        glBindVertexArray(vao);
        // A failed VAO bind must never redirect attribute changes to PlayerGl's default VAO.
        int error = glGetError();
        if (error != GL_NO_ERROR)
            throw new IllegalStateException("Relief setup error 0x" + Integer.toHexString(error));
        for (int i = 0; i < 3; i++) {
            int offset = first * WORDS * 4 + i * 16;
            if (packed) glVertexAttribIPointer(i, 4, GL_UNSIGNED_INT, WORDS * 4, offset);
            else glVertexAttribPointer(i, 4, GL_FLOAT, false, WORDS * 4, offset);
            glEnableVertexAttribArray(i);
            glVertexAttribDivisor(i, 1);
        }
    }

    private void upload(int[] words, int count) {
        // Dry floors and non-dungeon scenes never sample the shoreline tail.
        int rows = PlayerFrame.reliefRows(words);
        staging.clear();
        staging.put(words, HEADER, WIDTH * rows);
        staging.flip();
        glTexSubImage2D(GL_TEXTURE_2D, 0, 0, 0, WIDTH, rows, GL_RGBA, GL_UNSIGNED_BYTE, staging);
        staging.clear();
        staging.put(words, QUADS, count * WORDS);
        staging.flip();
        glBindBuffer(GL_ARRAY_BUFFER, instances);
        glBufferSubData(GL_ARRAY_BUFFER, 0, count * WORDS * 4, staging);
        if (words[2] > 0 && (terrain != words[1] || uploaded == terrain)) {
            attributes(cards, words[1], false);
        }
        terrain = words[1];
        uploaded = count;
        // Batch.map_pixel sets this bit for all dungeon layouts, including
        // painted rooms and summits. No map reads on a separate display.
        uploadedLens = words[8] == 0 ? lensNoMap : lens;
        int key = PlayerReliefShaders.variant(words[12], words[SKY], words[SKY + 1], words[SKY + 2]);
        world = key < 0 ? general : patterns[key];
    }

    private void resize(int scale) {
        int w = 16 * scale, h = 9 * scale;
        glActiveTexture(GL_TEXTURE1);
        glBindTexture(GL_TEXTURE_2D, scene);
        glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, w, h, 0, GL_RGBA, GL_UNSIGNED_BYTE, null);
        glBindRenderbuffer(GL_RENDERBUFFER, depth);
        glRenderbufferStorage(GL_RENDERBUFFER, GL_DEPTH_COMPONENT24, w, h);
        glBindRenderbuffer(GL_RENDERBUFFER, 0);
        glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, scene, 0);
        glFramebufferRenderbuffer(GL_FRAMEBUFFER, GL_DEPTH_ATTACHMENT, GL_RENDERBUFFER, depth);
        if (glCheckFramebufferStatus(GL_FRAMEBUFFER) != GL_FRAMEBUFFER_COMPLETE)
            throw new IllegalStateException("Incomplete relief framebuffer");
        allocated = scale;
    }

    private static boolean painted(int kind) {
        return kind == 1 || kind == 4 || kind == 5;
    }

    private static void lighting(int location, int[] words) {
        // Odd packet types use a painted foreground instead of a light mask.
        if ((words[12] & 1) != 0) glUniform3ui(location, 0, 0, 0);
        else glUniform3ui(location, words[SKY], words[SKY + 1], words[SKY + 2]);
    }

    private void drawWorld(int[] words, int phaseQ16, int scale, PlayerCamera view) {
        glBindFramebuffer(GL_FRAMEBUFFER, framebuffer);
        if (allocated != scale) resize(scale);
        glViewport(0, 0, 16 * scale, 9 * scale);
        glEnable(GL_DEPTH_TEST);
        glDepthFunc(GL_LEQUAL);
        glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
        boolean painted = painted(words[12]);
        float remaining = 1f - phaseQ16 / 65536f;
        float panX = view.panX, panY = view.panY;
        if (words[12] == 0 || words[2] > 0) {
            glUseProgram(world.id);
            glUniform4f(world.frame, words[3], words[4], remaining, light.seconds(words[7]));
            glUniform4f(world.scroll, words[5], words[6], panX, panY);
            glUniform2f(world.lean, view.leanX, view.leanY);
            glUniform2ui(world.extensions, words[10], words[11]);
            lighting(world.climate, words);
            light.bind(world.study);
        }
        if (painted) {
            glUseProgram(scenery);
            lighting(sceneryClimate, words);
            light.bind(sceneryStudy);
            glUniform4f(camera, words[3], words[4], remaining, light.seconds(words[7]));
            glUniform4f(motion, words[5], words[6], panX, panY);
            glUniform2f(sceneryLean, view.leanX, view.leanY);
            glUniform4f(bounds, words[14], words[15], words[13], words[12] == 5 ? 2 : words[12] == 4 ? 1 : 0);
        } else if (words[12] >= 2) {
            glUseProgram(summit);
            lighting(summitClimate, words);
            light.bind(summitStudy);
            glUniform4f(summitFrame, words[3], words[4], remaining, light.seconds(words[7]));
            glUniform4f(summitScroll, words[5], words[6], panX, panY);
            glUniform2f(summitLean, view.leanX, view.leanY);
        }
        glBindVertexArray(painted ? strips : geometry);
        if (painted) glDrawArraysInstanced(GL_TRIANGLE_STRIP, 0, words[12] == 5 ? 4 : 10, terrain);
        else glDrawArraysInstanced(GL_TRIANGLES, 0, 6, terrain);
        if (words[2] > 0) {
            if (words[12] != 0) glUseProgram(world.id);
            glBindVertexArray(cards);
            // Blend straight RGB but replace the lens tag. Combining card and
            // terrain alpha made the same team outline vary with the floor.
            glEnable(GL_BLEND);
            glBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA, GL_ONE, GL_ZERO);
            glDrawArraysInstanced(GL_TRIANGLES, 0, 6, words[2]);
            glDisable(GL_BLEND);
        }
        glInvalidateFramebuffer(GL_FRAMEBUFFER, 1, DISCARD_DEPTH, 0);
    }

    private void drawLens(int width, int height, int scale) {
        int w = 16 * scale, h = 9 * scale;
        glBindFramebuffer(GL_FRAMEBUFFER, 0);
        glDisable(GL_DEPTH_TEST);
        glViewport((width - w) / 2, (height - h) / 2, w, h);
        // Clear covers the whole output, including any black bars outside the viewport.
        glClear(GL_COLOR_BUFFER_BIT);
        glActiveTexture(GL_TEXTURE1);
        glBindTexture(GL_TEXTURE_2D, scene);
        glUseProgram(uploadedLens);
        light.bind(uploadedLens == lens ? lensStudy : noMapStudy);
        glBindVertexArray(fullscreen);
        glDrawArrays(GL_TRIANGLES, 0, 3);
    }
}
