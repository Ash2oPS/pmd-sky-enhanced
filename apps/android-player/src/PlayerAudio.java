package org.skyfoundation.player;

import android.content.Context;
import android.media.AudioAttributes;
import android.media.AudioDeviceInfo;
import android.media.AudioFocusRequest;
import android.media.AudioFormat;
import android.media.AudioManager;
import android.media.AudioRouting;
import android.media.AudioTrack;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;

/** Optional output. Never make guest progress depend on a speaker or a full queue. */
final class PlayerAudio implements AutoCloseable, AudioManager.OnAudioFocusChangeListener {
    static final class Profile {
        private Profile() { }

        static String select(String requested, String stored) {
            if (valid(requested)) return requested;
            return valid(stored) ? stored : "enhanced";
        }

        private static boolean valid(String name) {
            return "original".equals(name) || "enhanced".equals(name) || "enhanced+".equals(name);
        }

        // Stable JNI identifiers, independent of display settings.
        static int id(String name) {
            if ("original".equals(name)) return 0;
            return "enhanced+".equals(name) ? 2 : 1;
        }

        static int rate(int id) { return id == 0 ? 32768 : 48000; }
    }

    private static final int CHANNELS = AudioFormat.CHANNEL_OUT_STEREO;
    private static final int PCM = AudioFormat.ENCODING_PCM_16BIT;
    private final AudioManager manager;
    private final AudioAttributes attributes;
    private final int rate;
    private final AudioFocusRequest request;
    private final AudioRouting.OnRoutingChangedListener routing = this::onRoute;
    private final Handler main = new Handler(Looper.getMainLooper());
    private final PlayerPcmQueue queue = new PlayerPcmQueue();
    private final PlayerPcmQueue.Output output = this::write;
    private AudioTrack track;
    private AudioDeviceInfo device;
    private boolean audible, suspended, ownsFocusRequest, retried;

    PlayerAudio(Context owner, int profile) {
        rate = Profile.rate(profile);
        Log.i(PlayerActivity.TAG, "audio profile=" + profile + " rate=" + rate);
        manager = owner.getSystemService(AudioManager.class);
        attributes = new AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_GAME)
                .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build();
        request = new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
                .setAudioAttributes(attributes)
                .setWillPauseWhenDucked(true)
                .setOnAudioFocusChangeListener(this, main).build();
        try {
            track = openTrack();
            if (track == null) {
                Log.w(PlayerActivity.TAG, "audio unavailable");
                return;
            }
            synchronized (this) {
                ownsFocusRequest = manager.requestAudioFocus(request)
                        == AudioManager.AUDIOFOCUS_REQUEST_GRANTED;
                audible = ownsFocusRequest;
                if (!audible) Log.w(PlayerActivity.TAG, "audio focus denied");
            }
        } catch (RuntimeException unavailable) {
            Log.w(PlayerActivity.TAG, "audio initialization failed");
            retireTrack(true);
        }
    }

    private AudioTrack openTrack() {
        int minimum = AudioTrack.getMinBufferSize(rate, CHANNELS, PCM);
        if (minimum <= 0 || manager == null) return null;
        AudioFormat format = new AudioFormat.Builder().setEncoding(PCM)
                .setChannelMask(CHANNELS).setSampleRate(rate).build();
        AudioTrack opened = new AudioTrack.Builder().setAudioAttributes(attributes).setAudioFormat(format)
                .setTransferMode(AudioTrack.MODE_STREAM)
                .setBufferSizeInBytes(Math.max(8192, minimum)).build();
        try {
            opened.addOnRoutingChangedListener(routing, main);
            return opened;
        } catch (RuntimeException unavailable) {
            dispose(opened);
            throw unavailable;
        }
    }

    @Override public synchronized void onAudioFocusChange(int change) {
        if (!ownsFocusRequest || suspended) return;
        audible = change == AudioManager.AUDIOFOCUS_GAIN;
        if (!audible) silence();
        // Permanent loss needs a new, explicit activation. An old callback
        // cannot reclaim the focus that now belongs to another application.
        if (change == AudioManager.AUDIOFOCUS_LOSS) retireTrack(true);
    }

    private void silence() {
        queue.clear();
        if (track == null) return;
        try {
            track.pause();
            track.flush();
        } catch (RuntimeException error) {
            Log.w(PlayerActivity.TAG, "audio pause failed");
            retireTrack(true);
        }
    }

    private synchronized void onRoute(AudioRouting changed) {
        if (changed != track || track == null || suspended || !ownsFocusRequest) return;
        try {
            AudioDeviceInfo next = track.getRoutedDevice();
            // Some drivers report the same route again at every play().
            if (next != null && device != null && next.getId() == device.getId()
                    && next.getType() == device.getType()) return;
            device = next;
            if (queue.pending() != 0 || track.getPlayState() == AudioTrack.PLAYSTATE_PLAYING) {
                silence();
            }
        } catch (RuntimeException unavailable) {
            retireTrack(true);
        }
    }

    // Silence immediately on pause, even if a native step is still returning.
    synchronized void suspend() {
        suspended = true;
        audible = false;
        if (ownsFocusRequest) silence();
    }

    synchronized void submit(short[] source, int frames) {
        if (!audible || track == null) return;
        try {
            int sent = queue.submit(source, frames, output);
            if (sent < 0) {
                if (sent == AudioTrack.ERROR_DEAD_OBJECT && !retried) {
                    retried = true;
                    AudioTrack dead = track;
                    track = null;
                    device = null;
                    if (main.post(() -> replace(dead))) return;
                    track = dead;
                }
                Log.w(PlayerActivity.TAG, "audio write failed");
                retireTrack(true);
                return;
            }
            if (sent > 0 && track.getPlayState() != AudioTrack.PLAYSTATE_PLAYING) {
                track.play();
                device = track.getRoutedDevice();
            }
        } catch (RuntimeException error) {
            Log.w(PlayerActivity.TAG, "audio output failed");
            retireTrack(true);
        }
    }

    private int write(short[] samples, int shorts) {
        return track.write(samples, 0, shorts, AudioTrack.WRITE_NON_BLOCKING);
    }

    // At most one replacement per active session. Construction must never
    // stall the emulation thread, and it must not request focus a second time.
    private void replace(AudioTrack dead) {
        dispose(dead);
        synchronized (this) {
            if (suspended || !ownsFocusRequest) return;
        }
        try {
            new Thread(this::reopen, "SkyAudioRecovery").start();
        } catch (RuntimeException unavailable) {
            retireTrack(true);
        }
    }

    private void reopen() {
        AudioTrack fresh;
        try {
            fresh = openTrack();
        } catch (RuntimeException unavailable) {
            fresh = null;
        }
        synchronized (this) {
            if (fresh == null) {
                Log.w(PlayerActivity.TAG, "audio recovery failed");
                retireTrack(true);
                return;
            }
            if (!suspended && ownsFocusRequest) {
                track = fresh;
                return;
            }
        }
        dispose(fresh);
    }

    private synchronized void retireTrack(boolean failed) {
        AudioTrack retired = track;
        if (retired == null && !ownsFocusRequest) return;
        track = null;
        audible = false;
        boolean abandon = ownsFocusRequest;
        ownsFocusRequest = false;
        int remaining = queue.pending();
        queue.clear();
        // A terminal failure must return focus even if the foreground session
        // continues silently. Keep cleanup off the submission path.
        if (failed && main.post(() -> release(retired, abandon, remaining))) return;
        release(retired, abandon, remaining);
    }

    private void dispose(AudioTrack retired) {
        try {
            retired.removeOnRoutingChangedListener(routing);
        } catch (RuntimeException ignored) {
            // An invalidated device may already have removed its listener.
        }
        try {
            retired.release();
        } catch (RuntimeException ignored) {
            Log.w(PlayerActivity.TAG, "audio release failed");
        }
    }

    private void release(AudioTrack retired, boolean abandon, int remaining) {
        int underruns = -1, capacity = -1, size = -1, start = -1;
        if (retired != null) {
            try {
                underruns = retired.getUnderrunCount();
                capacity = retired.getBufferCapacityInFrames();
                size = retired.getBufferSizeInFrames();
                if (Build.VERSION.SDK_INT >= 31) start = retired.getStartThresholdInFrames();
            } catch (RuntimeException ignored) {
                // A disconnected device may no longer answer metric queries.
            }
            dispose(retired);
        }
        if (abandon) {
            try {
                if (manager.abandonAudioFocusRequest(request)
                        != AudioManager.AUDIOFOCUS_REQUEST_GRANTED) {
                    Log.w(PlayerActivity.TAG, "audio focus release refused");
                }
            } catch (RuntimeException ignored) {
                Log.w(PlayerActivity.TAG, "audio focus release failed");
            }
        }
        Log.i(PlayerActivity.TAG, "audio writes=" + queue.writes() + " partial=" + queue.partial()
                + " zero=" + queue.zero() + " underruns=" + underruns
                + " offered=" + queue.offered() + " accepted=" + queue.accepted()
                + " peak=" + queue.peak() + " remaining=" + remaining
                + " dropped=" + queue.dropped() + " cleared=" + queue.cleared()
                + " capacity=" + capacity + " size=" + size + " threshold=" + start);
    }

    @Override public void close() {
        retireTrack(false);
    }
}
