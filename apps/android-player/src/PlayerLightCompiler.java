package org.skyfoundation.player;

import android.opengl.EGLConfig;
import android.opengl.EGLContext;
import android.opengl.EGLDisplay;
import android.opengl.EGLSurface;
import android.util.Log;
import java.nio.ByteBuffer;

import static android.opengl.EGL14.*;
import static android.opengl.GLES30.*;

/**
 * Compile in a private EGL context. Concurrent draws on a shared object
 * namespace can race in the driver. Only an in-memory program binary ever
 * changes hands, and it lives for at most one pending request.
 */
final class PlayerLightCompiler implements AutoCloseable {
    static final int FAILED = -1, UNAVAILABLE = -2;

    interface Backend {
        boolean open();
        int compile(int profile); // Worker. Return byte length or a refusal.
        int load(int length);     // Sole render thread. Return its own GL name.
        void close();
    }

    private final Backend backend;
    private final Thread worker;
    // Guarded by this. No GL call, driver wait or join holds the mailbox lock.
    private int wanted, ready, result;
    private boolean stopped;

    static PlayerLightCompiler start(EGLDisplay display, EGLConfig config) {
        // Translation layers using a single Direct3D device can reject
        // concurrent draws even on separate contexts.
        String renderer = glGetString(GL_RENDERER);
        if (renderer == null || renderer.contains("Direct3D")) return null;
        int[] formats = new int[1];
        glGetIntegerv(GL_NUM_PROGRAM_BINARY_FORMATS, formats, 0);
        if (formats[0] == 0) return null;
        return new PlayerLightCompiler(new Isolated(display, config));
    }

    PlayerLightCompiler(Backend backend) {
        this.backend = backend;
        Thread thread;
        try {
            thread = new Thread(this::run, "Sky light compiler");
            thread.start();
        } catch (RuntimeException | OutOfMemoryError failure) {
            thread = null;
            stopped = true;
        }
        worker = thread;
    }

    /** Poll only from the GL owner. A positive return is its new program. */
    int take(int profile) {
        int length;
        synchronized (this) {
            if (stopped) return UNAVAILABLE;
            if (profile <= 0 || profile > PlayerLightShaders.COUNT) return FAILED;
            if (ready != profile) {
                if (wanted != profile) {
                    wanted = profile;
                    notifyAll();
                }
                return 0;
            }
            if (result == FAILED) {
                wanted = profile;
                return FAILED;
            }
            length = result;
            wanted = ready = result = 0;
        }
        // The worker cannot reuse the buffer until this thread makes
        // another request. A rejected import falls back to local linking.
        int program = backend.load(length);
        if (program == UNAVAILABLE) stop();
        return program;
    }

    private void run() {
        try {
            if (!backend.open()) return;
            for (;;) {
                int next;
                synchronized (this) {
                    while (!stopped && (wanted == 0 || wanted == ready)) wait();
                    if (stopped) return;
                    next = wanted;
                    ready = result = 0;
                }
                int bytes = backend.compile(next);
                if (bytes == UNAVAILABLE) return;
                synchronized (this) {
                    if (!stopped && wanted == next) {
                        ready = next;
                        result = bytes > 0 ? bytes : FAILED;
                    }
                }
            }
        } catch (InterruptedException interrupted) {
            Thread.currentThread().interrupt();
        } catch (RuntimeException | OutOfMemoryError failure) {
            Log.w("SkyPlayer", "Light compiler unavailable", failure);
        } finally {
            stop();
            backend.close();
        }
    }

    private synchronized void stop() {
        stopped = true;
        notifyAll();
    }

    /** Retire the worker before releasing its borrowed display. */
    @Override public void close() {
        stop();
        boolean interrupted = false;
        while (worker != null && worker.isAlive()) {
            try {
                worker.join();
            } catch (InterruptedException wait) {
                interrupted = true;
            }
        }
        if (interrupted) Thread.currentThread().interrupt();
    }

    private static final class Isolated implements Backend {
        // No driver output on disk. Keep one bounded staging area per window.
        private static final int MAX_BYTES = 2 * 1024 * 1024;
        private final EGLDisplay display;
        private final EGLConfig config;
        private final int[] length = new int[1], format = new int[1];
        private EGLSurface surface;
        private EGLContext context;
        private ByteBuffer bytes;
        private boolean current;

        Isolated(EGLDisplay display, EGLConfig config) {
            this.display = display;
            this.config = config;
        }

        @Override public boolean open() {
            // Window-only configurations need a compatible ES 3 pbuffer configuration.
            int[] flags = new int[1];
            if (!eglGetConfigAttrib(display, config, EGL_SURFACE_TYPE, flags, 0)) return false;
            EGLConfig chosen = config;
            if ((flags[0] & EGL_PBUFFER_BIT) == 0) {
                EGLConfig[] match = new EGLConfig[1];
                int[] attributes = { EGL_SURFACE_TYPE, EGL_PBUFFER_BIT, EGL_RENDERABLE_TYPE,
                        android.opengl.EGLExt.EGL_OPENGL_ES3_BIT_KHR, EGL_RED_SIZE, 8,
                        EGL_GREEN_SIZE, 8, EGL_BLUE_SIZE, 8, EGL_ALPHA_SIZE, 8, EGL_NONE };
                if (!eglChooseConfig(display, attributes, 0, match, 0, 1, flags, 0)
                        || flags[0] == 0 || match[0] == null) return false;
                chosen = match[0];
            }
            surface = eglCreatePbufferSurface(display, chosen,
                    new int[] { EGL_WIDTH, 1, EGL_HEIGHT, 1, EGL_NONE }, 0);
            if (surface == null || EGL_NO_SURFACE.equals(surface)) return false;
            context = eglCreateContext(display, chosen, EGL_NO_CONTEXT,
                    new int[] { EGL_CONTEXT_CLIENT_VERSION, 3, EGL_NONE }, 0);
            if (context == null || EGL_NO_CONTEXT.equals(context)) return false;
            current = eglMakeCurrent(display, surface, surface, context);
            return current;
        }

        private static void clearErrors() {
            for (int i = 0; i < 16 && glGetError() != GL_NO_ERROR; ++i) { }
        }

        @Override public int compile(int profile) {
            int program = 0;
            try {
                program = PlayerReliefGl.program(PlayerLightShaders.VERTEX,
                        PlayerLightShaders.fragment(profile), true);
                // Retrieving the linked binary forces deferred shader work
                // without ever submitting a second draw beside the owner.
                glGetProgramiv(program, GL_PROGRAM_BINARY_LENGTH, length, 0);
                int n = length[0];
                if (glGetError() != GL_NO_ERROR || n < 1 || n > MAX_BYTES) return UNAVAILABLE;
                if (bytes == null || bytes.capacity() < n)
                    bytes = ByteBuffer.allocateDirect(Integer.highestOneBit((n - 1) | 1) << 1);
                bytes.clear();
                glGetProgramBinary(program, n, length, 0, format, 0, bytes);
                return glGetError() == GL_NO_ERROR && length[0] > 0 && length[0] <= n
                        ? length[0] : UNAVAILABLE;
            } catch (RuntimeException failure) {
                Log.w("SkyPlayer", "Cannot link light profile " + profile, failure);
                return FAILED;
            } finally {
                if (program != 0) glDeleteProgram(program);
                clearErrors();
            }
        }

        @Override public int load(int size) {
            int id = glCreateProgram();
            boolean linked = false;
            try {
                if (id == 0) return UNAVAILABLE;
                bytes.position(0);
                bytes.limit(size);
                glProgramBinary(id, format[0], bytes, size);
                glGetProgramiv(id, GL_LINK_STATUS, length, 0);
                linked = glGetError() == GL_NO_ERROR && length[0] != 0;
                return linked ? id : UNAVAILABLE;
            } catch (RuntimeException failure) {
                Log.w("SkyPlayer", "Local light program required", failure);
                return UNAVAILABLE;
            } finally {
                if (!linked) {
                    if (id != 0) glDeleteProgram(id);
                    clearErrors();
                }
            }
        }

        @Override public void close() {
            bytes = null;
            if (current) eglMakeCurrent(display, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT);
            if (surface != null && !EGL_NO_SURFACE.equals(surface)) eglDestroySurface(display, surface);
            if (context != null && !EGL_NO_CONTEXT.equals(context)) eglDestroyContext(display, context);
            eglReleaseThread();
        }
    }
}
