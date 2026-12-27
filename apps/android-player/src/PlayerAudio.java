package org.skyfoundation.player;

import android.content.Context;
import android.media.AudioAttributes;
import android.media.AudioFocusRequest;
import android.media.AudioFormat;
import android.media.AudioManager;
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
    private final AudioFocusRequest request;
    private final Handler main = new Handler(Looper.getMainLooper());
    private final PlayerPcmQueue queue = new PlayerPcmQueue();
    private final PlayerPcmQueue.Output output = this::write;
    private AudioTrack track;
    private boolean audible, suspended, ownsFocusRequest;

    PlayerAudio(Context owner, int profile) {
        int rate = Profile.rate(profile);
        Log.i(PlayerActivity.TAG, "audio profile=" + profile + " rate=" + rate);
        manager = owner.getSystemService(AudioManager.class);
        AudioAttributes attributes = new AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_GAME)
                .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build();
        request = new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
                .setAudioAttributes(attributes)
                .setWillPauseWhenDucked(true)
                .setOnAudioFocusChangeListener(this, main).build();
        try {
            int minimum = AudioTrack.getMinBufferSize(rate, CHANNELS, PCM);
            if (minimum <= 0 || manager == null) {
                Log.w(PlayerActivity.TAG, "audio unavailable");
                return;
            }
            AudioFormat format = new AudioFormat.Builder().setEncoding(PCM)
                    .setChannelMask(CHANNELS).setSampleRate(rate).build();
            track = new AudioTrack.Builder().setAudioAttributes(attributes).setAudioFormat(format)
                    .setTransferMode(AudioTrack.MODE_STREAM)
                    .setBufferSizeInBytes(Math.max(8192, minimum)).build();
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

    @Override public synchronized void onAudioFocusChange(int change) {
        if (track == null || !ownsFocusRequest) return;
        audible = !suspended && change == AudioManager.AUDIOFOCUS_GAIN;
        if (!audible) {
            try {
                track.pause();
                track.flush();
                queue.clear();
            } catch (RuntimeException error) {
                Log.w(PlayerActivity.TAG, "audio pause failed");
                retireTrack(true);
            }
        }
    }

    // Silence immediately on pause, even if a native step is still returning.
    synchronized void suspend() {
        suspended = true;
        onAudioFocusChange(AudioManager.AUDIOFOCUS_LOSS);
    }

    synchronized void submit(short[] source, int frames) {
        if (!audible || track == null) return;
        try {
            int sent = queue.submit(source, frames, output);
            if (sent < 0) {
                Log.w(PlayerActivity.TAG, "audio write failed");
                retireTrack(true);
                return;
            }
            if (sent > 0 && track.getPlayState() != AudioTrack.PLAYSTATE_PLAYING) track.play();
        } catch (RuntimeException error) {
            Log.w(PlayerActivity.TAG, "audio output failed");
            retireTrack(true);
        }
    }

    private int write(short[] samples, int shorts) {
        return track.write(samples, 0, shorts, AudioTrack.WRITE_NON_BLOCKING);
    }

    private synchronized void retireTrack(boolean failed) {
        AudioTrack retired = track;
        if (retired == null) return;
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

    private void release(AudioTrack retired, boolean abandon, int remaining) {
        int underruns = -1, capacity = -1, size = -1, start = -1;
        try {
            underruns = retired.getUnderrunCount();
            capacity = retired.getBufferCapacityInFrames();
            size = retired.getBufferSizeInFrames();
            if (Build.VERSION.SDK_INT >= 31) start = retired.getStartThresholdInFrames();
        } catch (RuntimeException ignored) {
            // A disconnected device may no longer answer metric queries.
        }
        try {
            retired.release();
        } catch (RuntimeException ignored) {
            Log.w(PlayerActivity.TAG, "audio release failed");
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
