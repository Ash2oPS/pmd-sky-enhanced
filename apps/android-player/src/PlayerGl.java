package org.skyfoundation.player;

import android.opengl.EGLConfig;
import android.opengl.EGLContext;
import android.opengl.EGLDisplay;
import android.opengl.EGLExt;
import android.opengl.EGLSurface;
import android.view.Surface;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.IntBuffer;

import static android.opengl.EGL14.*;
import static android.opengl.GLES30.*;

/**
 * One exclusive EGL context on one caller-owned rendering thread. The caller
 * owns the Surface, its lifetime fence, the presentation clock and all input.
 * A driver failure retires this renderer. Recreate it after surface loss.
 */
final class PlayerGl implements AutoCloseable, PlayerTarget {
    private static final int LIMIT = 256;
    private static final int WORDS = 10;
    private static final int STRIDE = 8 * 4;
    private static final int MAX_SIDE = 16384;
    private static final int MAX_TEXELS = 16 * 1024 * 1024;

    // One instance per rectangle. Four exact corners form a triangle strip.
    private static final String VERTEX =
            "#version 300 es\n"
            + "precision highp float;\n"
            + "precision highp int;\n"
            + "layout(location=0) in ivec4 src;\n"
            + "layout(location=1) in ivec4 dst;\n"
            + "uniform ivec2 canvas;\n"
            + "flat out ivec4 region;\n"
            + "flat out ivec4 target;\n"
            + "void main() {\n"
            + "  ivec2 corner = ivec2(gl_VertexID & 1, gl_VertexID >> 1);\n"
            + "  vec2 p = vec2(dst.xy + corner * dst.zw) / vec2(canvas);\n"
            + "  gl_Position = vec4(p * vec2(2.0,-2.0) + vec2(-1.0,1.0), 0.0, 1.0);\n"
            + "  region = src;\n"
            + "  target = dst;\n"
            + "}\n";

    // Map the physical pixel center to one source texel. The first uploaded
    // row is the top row. AARRGGBB stored little-endian arrives as B,G,R,A.
    private static final String FRAGMENT =
            "#version 300 es\n"
            + "precision highp float;\n"
            + "precision highp int;\n"
            + "uniform highp sampler2D atlas;\n"
            + "uniform ivec2 canvas;\n"
            + "flat in ivec4 region;\n"
            + "flat in ivec4 target;\n"
            + "out vec4 color;\n"
            + "void main() {\n"
            + "  ivec2 pixel = ivec2(int(gl_FragCoord.x), canvas.y - 1 - int(gl_FragCoord.y));\n"
            + "  ivec2 cell = pixel - target.xy;\n"
            + "  ivec2 uv = region.xy + ((cell * 2 + 1) * region.zw) / (target.zw * 2);\n"
            + "  vec4 value = texelFetch(atlas, uv, 0);\n"
            + "  if (value.a == 0.0) discard;\n"
            + "  color = value.bgra;\n"
            + "}\n";

    // Only the display connection is shared. Contexts and all GL objects
    // are independent. Never terminate it while another panel still uses it.
    private static EGLDisplay connection;
    private static int users;

    private static synchronized EGLDisplay acquire() {
        if (users == 0) {
            EGLDisplay d = eglGetDisplay(EGL_DEFAULT_DISPLAY);
            if (d == null || EGL_NO_DISPLAY.equals(d)) throw eglError("eglGetDisplay");
            int[] version = new int[2];
            if (!eglInitialize(d, version, 0, version, 1)) throw eglError("eglInitialize");
            connection = d;
        }
        users++;
        return connection;
    }

    private static synchronized boolean release() {
        if (--users != 0) return true;
        EGLDisplay d = connection;
        connection = null;
        return eglTerminate(d);
    }

    private final Thread owner = Thread.currentThread();
    private final IntBuffer rectangles = buffer(LIMIT * STRIDE);
    private EGLDisplay display;
    private EGLContext context = EGL_NO_CONTEXT;
    private EGLSurface output = EGL_NO_SURFACE;
    private IntBuffer pixels;
    private int width, height, maxWidth, maxHeight, maxTexture;
    private int textureWidth, textureHeight, canvas;
    private int rectanglesProgram, rectanglesTexture, rectanglesBuffer;
    private PlayerReliefGl relief;
    private EGLConfig windowConfig;
    private PlayerLightCompiler lightCompiler;
    private boolean closed;

    PlayerGl(Surface surface, int width, int height) {
        this(surface, width, height, false);
    }

    /** Exercise the identical draw path without a window or a Surface owner. */
    static PlayerGl pbuffer(int width, int height) {
        return new PlayerGl(null, width, height, true);
    }

    private PlayerGl(Surface surface, int width, int height, boolean offscreen) {
        if (width <= 0 || height <= 0 || width > MAX_SIDE || height > MAX_SIDE)
            throw new IllegalArgumentException("Invalid output size");
        if (!offscreen && (surface == null || !surface.isValid()))
            throw new IllegalArgumentException("Invalid surface");
        if (!EGL_NO_CONTEXT.equals(eglGetCurrentContext()))
            throw new IllegalStateException("Rendering thread already owns an EGL context");
        try {
            display = acquire();
            EGLConfig config = chooseConfig(offscreen ? EGL_PBUFFER_BIT : EGL_WINDOW_BIT);
            if (!offscreen) windowConfig = config;
            context = eglCreateContext(display, config, EGL_NO_CONTEXT,
                    new int[] { EGL_CONTEXT_CLIENT_VERSION, 3, EGL_NONE }, 0);
            if (context == null || EGL_NO_CONTEXT.equals(context)) throw eglError("eglCreateContext");
            output = offscreen
                    ? eglCreatePbufferSurface(display, config,
                            new int[] { EGL_WIDTH, width, EGL_HEIGHT, height, EGL_NONE }, 0)
                    : eglCreateWindowSurface(display, config, surface, new int[] { EGL_NONE }, 0);
            if (output == null || EGL_NO_SURFACE.equals(output)) throw eglError("eglCreateSurface");
            if (!eglMakeCurrent(display, output, output, context)) throw eglError("eglMakeCurrent");
            setup();
            resize(width, height);
        } catch (RuntimeException | Error failure) {
            retire(failure);
            throw failure;
        }
    }

    private EGLConfig chooseConfig(int kind) {
        int[] attributes = {
            EGL_SURFACE_TYPE, kind, EGL_RENDERABLE_TYPE, EGLExt.EGL_OPENGL_ES3_BIT_KHR,
            EGL_RED_SIZE, 8, EGL_GREEN_SIZE, 8, EGL_BLUE_SIZE, 8, EGL_ALPHA_SIZE, 8,
            EGL_DEPTH_SIZE, 0, EGL_STENCIL_SIZE, 0, EGL_SAMPLE_BUFFERS, 0, EGL_NONE
        };
        int[] count = new int[1];
        if (!eglChooseConfig(display, attributes, 0, null, 0, 0, count, 0))
            throw eglError("eglChooseConfig");
        if (count[0] <= 0) throw new IllegalStateException("No GLES 3 configuration");
        EGLConfig[] choices = new EGLConfig[count[0]];
        if (!eglChooseConfig(display, attributes, 0, choices, 0, choices.length, count, 0))
            throw eglError("eglChooseConfig");
        int[] value = new int[1];
        int[] properties = { EGL_RED_SIZE, EGL_GREEN_SIZE, EGL_BLUE_SIZE, EGL_ALPHA_SIZE, EGL_SAMPLES };
        for (int i = 0; i < count[0]; i++) {
            boolean exact = true;
            for (int property : properties) {
                if (!eglGetConfigAttrib(display, choices[i], property, value, 0))
                    throw eglError("eglGetConfigAttrib");
                if (value[0] != (property == EGL_SAMPLES ? 0 : 8)) exact = false;
            }
            if (exact) return choices[i];
        }
        throw new IllegalStateException("No single-sample RGBA8 configuration");
    }

    private static IntBuffer buffer(int bytes) {
        return ByteBuffer.allocateDirect(bytes).order(ByteOrder.LITTLE_ENDIAN).asIntBuffer();
    }

    private static int shader(int kind, String source, int[] status) {
        int id = glCreateShader(kind);
        if (id == 0) throw new IllegalStateException("Shader creation failed");
        glShaderSource(id, source);
        glCompileShader(id);
        glGetShaderiv(id, GL_COMPILE_STATUS, status, 0);
        if (status[0] == 0)
            throw new IllegalStateException("GLES shader compilation failed: " + glGetShaderInfoLog(id));
        return id;
    }

    private void setup() {
        int[] info = new int[2];
        glGetIntegerv(GL_MAX_VIEWPORT_DIMS, info, 0);
        maxWidth = Math.min(info[0], MAX_SIDE);
        maxHeight = Math.min(info[1], MAX_SIDE);
        glGetIntegerv(GL_MAX_TEXTURE_SIZE, info, 0);
        maxTexture = Math.min(info[0], MAX_SIDE);
        int program = glCreateProgram();
        if (program == 0) throw new IllegalStateException("GLES program creation failed");
        int vertex = shader(GL_VERTEX_SHADER, VERTEX, info);
        int fragment = shader(GL_FRAGMENT_SHADER, FRAGMENT, info);
        glAttachShader(program, vertex);
        glAttachShader(program, fragment);
        glLinkProgram(program);
        glDeleteShader(vertex);
        glDeleteShader(fragment);
        glGetProgramiv(program, GL_LINK_STATUS, info, 0);
        if (info[0] == 0)
            throw new IllegalStateException("GLES program link failed: " + glGetProgramInfoLog(program));
        glUseProgram(program);
        rectanglesProgram = program;
        canvas = glGetUniformLocation(program, "canvas");
        int atlas = glGetUniformLocation(program, "atlas");
        if (canvas < 0 || atlas < 0) throw new IllegalStateException("Missing GLES uniform");
        glUniform1i(atlas, 0);
        glActiveTexture(GL_TEXTURE0);
        glGenTextures(1, info, 0);
        rectanglesTexture = info[0];
        glBindTexture(GL_TEXTURE_2D, info[0]);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
        glGenBuffers(1, info, 0);
        rectanglesBuffer = info[0];
        glBindBuffer(GL_ARRAY_BUFFER, info[0]);
        glBufferData(GL_ARRAY_BUFFER, LIMIT * STRIDE, null, GL_STREAM_DRAW);
        for (int i = 0; i < 2; i++) {
            glVertexAttribIPointer(i, 4, GL_INT, STRIDE, i * 16);
            glEnableVertexAttribArray(i);
            glVertexAttribDivisor(i, 1);
        }
        glDisable(GL_DITHER);
        glDisable(GL_BLEND);
        glDisable(GL_DEPTH_TEST);
        glClearColor(0, 0, 0, 1);
        checkGl("GLES initialization");
    }

    @Override public void resize(int width, int height) {
        requireOpen();
        if (width <= 0 || height <= 0 || width > maxWidth || height > maxHeight)
            throw new IllegalArgumentException("Invalid viewport");
        glViewport(0, 0, width, height);
        glUniform2i(canvas, width, height);
        checkGl("Viewport");
        this.width = width;
        this.height = height;
    }

    /** Straight AARRGGBB. Window plates, outlines and cast shadows can carry partial alpha. */
    @Override public void upload(int[] source, int width, int height) {
        upload(source, 0, width, height);
    }

    private void upload(int[] source, int offset, int width, int height) {
        requireOpen();
        if (source == null || width <= 0 || height <= 0 || width > maxTexture || height > maxTexture
                || width * height > MAX_TEXELS || offset < 0 || offset > source.length - width * height)
            throw new IllegalArgumentException("Invalid atlas");
        int size = width * height;
        if (pixels == null || pixels.capacity() < size) {
            try {
                pixels = buffer(size * 4);
            } catch (OutOfMemoryError error) {
                throw new IllegalStateException("Cannot allocate atlas staging buffer", error);
            }
        }
        pixels.clear();
        pixels.put(source, offset, size);
        pixels.flip();
        if (textureWidth == width && textureHeight == height) {
            glTexSubImage2D(GL_TEXTURE_2D, 0, 0, 0, width, height, GL_RGBA, GL_UNSIGNED_BYTE, pixels);
        } else {
            glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0, GL_RGBA, GL_UNSIGNED_BYTE, pixels);
        }
        checkGl("Atlas upload");
        textureWidth = width;
        textureHeight = height;
    }

    // Round exactly once in physical pixels, with half-ties towards +infinity.
    private static int interpolate(int from, int to, int phase) {
        return (int) (((long) from * (65536 - phase) + (long) to * phase + 32768) >> 16);
    }

    void draw(int[] commands, int count, int phaseQ16) {
        draw(commands, count, phaseQ16, false);
    }

    @Override public void draw(int[] commands, int count, int phaseQ16, boolean composite) {
        requireOpen();
        batch(commands, count, phaseQ16, composite, true);
        swap();
    }

    private void batch(int[] commands, int count, int phaseQ16, boolean composite, boolean clear) {
        if (count < 0 || count > LIMIT || commands == null || count * WORDS > commands.length
                || phaseQ16 < 0 || phaseQ16 > 65536)
            throw new IllegalArgumentException("Invalid rectangle batch");
        rectangles.clear();
        for (int i = 0; i < count * WORDS; i += WORDS) {
            int x = commands[i], y = commands[i + 1];
            int w = commands[i + 2], h = commands[i + 3];
            int dw = commands[i + 8], dh = commands[i + 9];
            // (2*65535 - 1)*16384 fits a signed 32-bit fragment calculation.
            if (x < 0 || y < 0 || w <= 0 || h <= 0 || x > textureWidth - w || y > textureHeight - h
                    || dw <= 0 || dh <= 0 || dw > 65535 || dh > 65535 || w * dh != h * dw)
                throw new IllegalArgumentException("Invalid atlas rectangle or aspect ratio");
            int left = interpolate(commands[i + 4], commands[i + 6], phaseQ16);
            int top = interpolate(commands[i + 5], commands[i + 7], phaseQ16);
            if (left >= width || top >= height || left <= -dw || top <= -dh) continue;
            rectangles.put(x).put(y).put(w).put(h);
            rectangles.put(left).put(top).put(dw).put(dh);
        }
        // Validate the entire batch before clearing or submitting any pixels.
        int bytes = rectangles.position() * 4;
        if (clear) glClear(GL_COLOR_BUFFER_BIT);
        if (bytes != 0) {
            rectangles.flip();
            glBufferSubData(GL_ARRAY_BUFFER, 0, bytes, rectangles);
            if (composite) {
                glEnable(GL_BLEND);
                glBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA, GL_ONE, GL_ONE_MINUS_SRC_ALPHA);
            }
            glDrawArraysInstanced(GL_TRIANGLE_STRIP, 0, 4, bytes / STRIDE);
            if (composite) glDisable(GL_BLEND);
        }
        checkGl("Rectangle batch");
    }

    // Diagnostic pbuffers stay deterministic. A live window can keep drawing
    // while the first program for the next dungeon is being prepared.
    private PlayerReliefGl newRelief() {
        if (windowConfig != null && lightCompiler == null) {
            lightCompiler = PlayerLightCompiler.start(display, windowConfig);
        }
        return new PlayerReliefGl(lightCompiler);
    }

    /** Called on the GL owner while the engine opens its inputs. No draw or swap. */
    void warmRelief() {
        requireOpen();
        if (relief != null) return;
        PlayerReliefGl prepared = newRelief();
        try {
            prepared.preparePrograms();
        } finally {
            glUseProgram(rectanglesProgram);
        }
        checkGl("Relief warm-up");
        relief = prepared;
    }

    @Override public boolean relief(int[] words, int used, int phase, boolean fresh,
            int[] overlay, int count, PlayerCamera camera) {
        requireOpen();
        if (!PlayerFrame.validRelief(words, used) || (words[9] == 0) != (count == 0)
                || count < 0 || count > LIMIT
                || (count > 0 && (overlay == null || overlay.length < count * WORDS))) return false;
        if (relief == null) relief = newRelief();
        boolean drawn = relief.draw(words, used, width, height, phase, fresh, camera);
        // Restore the ordinary pass even after a failed first compilation.
        glUseProgram(rectanglesProgram);
        glBindTexture(GL_TEXTURE_2D, rectanglesTexture);
        glBindBuffer(GL_ARRAY_BUFFER, rectanglesBuffer);
        checkGl("Relief handoff");
        if (!drawn) return false;
        if (count > 0) {
            if (fresh) upload(words, used - PlayerFrame.PANEL, 256, 192);
            batch(overlay, count, phase, true, false);
        }
        swap();
        return true;
    }

    private void swap() {
        if (!eglSwapBuffers(display, output)) {
            IllegalStateException failure = eglError("eglSwapBuffers");
            retire(failure);
            throw failure;
        }
    }

    private static IllegalStateException eglError(String operation) {
        return new IllegalStateException(operation + " failed, EGL 0x" + Integer.toHexString(eglGetError()));
    }

    private void checkGl(String operation) {
        int error = glGetError();
        if (error == GL_NO_ERROR) return;
        IllegalStateException failure = new IllegalStateException(
                operation + " failed, GL 0x" + Integer.toHexString(error));
        retire(failure);
        throw failure;
    }

    private void retire(Throwable failure) {
        try {
            close();
        } catch (RuntimeException cleanup) {
            failure.addSuppressed(cleanup);
        }
    }

    private void requireOpen() {
        if (Thread.currentThread() != owner) throw new IllegalStateException("Wrong rendering thread");
        if (closed) throw new IllegalStateException("Closed renderer");
    }

    @Override public void close() {
        if (Thread.currentThread() != owner) throw new IllegalStateException("Wrong rendering thread");
        if (closed) return;
        closed = true;
        pixels = null;
        relief = null;
        if (display == null) return;
        // The private light compiler borrows the same display.
        if (lightCompiler != null) {
            lightCompiler.close();
            lightCompiler = null;
        }
        boolean ok = true;
        if (context != null && !EGL_NO_CONTEXT.equals(context)
                && context.equals(eglGetCurrentContext())) {
            ok = eglMakeCurrent(display, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT);
        }
        if (output != null && !EGL_NO_SURFACE.equals(output))
            ok &= eglDestroySurface(display, output);
        if (context != null && !EGL_NO_CONTEXT.equals(context))
            ok &= eglDestroyContext(display, context);
        ok &= release();
        display = null;
        if (!ok) throw eglError("EGL cleanup");
    }
}
