package org.skyfoundation.player;

import android.content.Context;
import android.media.AudioAttributes;
import android.media.AudioFocusRequest;
import android.media.AudioFormat;
import android.media.AudioManager;
import android.media.AudioTrack;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;

/** Optional output. Never make guest progress depend on a speaker or a full queue. */
final class PlayerAudio implements AutoCloseable, AudioManager.OnAudioFocusChangeListener {
    private static final int RATE = 32768;
    private static final int CHANNELS = AudioFormat.CHANNEL_OUT_STEREO;
    private static final int PCM = AudioFormat.ENCODING_PCM_16BIT;
    private final AudioManager manager;
    private final AudioFocusRequest request;
    private final short[] queue = new short[4096];
    private AudioTrack track;
    private int used;
    private boolean audible, suspended;

    PlayerAudio(Context owner) {
        manager = owner.getSystemService(AudioManager.class);
        AudioAttributes attributes = new AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_GAME)
                .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build();
        request = new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
                .setAudioAttributes(attributes)
                .setWillPauseWhenDucked(true)
                .setOnAudioFocusChangeListener(this, new Handler(Looper.getMainLooper())).build();
        try {
            int minimum = AudioTrack.getMinBufferSize(RATE, CHANNELS, PCM);
            if (minimum <= 0 || manager == null) {
                Log.w(PlayerActivity.TAG, "audio unavailable");
                return;
            }
            AudioFormat format = new AudioFormat.Builder().setEncoding(PCM)
                    .setChannelMask(CHANNELS).setSampleRate(RATE).build();
            track = new AudioTrack.Builder().setAudioAttributes(attributes).setAudioFormat(format)
                    .setTransferMode(AudioTrack.MODE_STREAM)
                    .setBufferSizeInBytes(Math.max(8192, minimum)).build();
            synchronized (this) {
                audible = manager.requestAudioFocus(request) == AudioManager.AUDIOFOCUS_REQUEST_GRANTED;
                if (!audible) Log.w(PlayerActivity.TAG, "audio focus denied");
            }
        } catch (RuntimeException unavailable) {
            Log.w(PlayerActivity.TAG, "audio initialization failed");
            retireTrack();
        }
    }

    @Override public synchronized void onAudioFocusChange(int change) {
        if (track == null) return;
        audible = !suspended && change == AudioManager.AUDIOFOCUS_GAIN;
        if (!audible) {
            try {
                track.pause();
                track.flush();
                used = 0;
            } catch (RuntimeException error) {
                Log.w(PlayerActivity.TAG, "audio pause failed");
                retireTrack();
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
        int n = frames * 2;
        if (used + n > queue.length) used = 0;
        System.arraycopy(source, 0, queue, used, n);
        used += n;
        if (used == 0) return;
        try {
            int sent = track.write(queue, 0, used, AudioTrack.WRITE_NON_BLOCKING);
            if (sent < 0) {
                Log.w(PlayerActivity.TAG, "audio write failed");
                retireTrack();
                return;
            }
            used -= sent;
            if (used > 0) System.arraycopy(queue, sent, queue, 0, used);
            if (sent > 0 && track.getPlayState() != AudioTrack.PLAYSTATE_PLAYING) track.play();
        } catch (RuntimeException error) {
            Log.w(PlayerActivity.TAG, "audio output failed");
            retireTrack();
        }
    }

    private synchronized void retireTrack() {
        audible = false;
        used = 0;
        if (track != null) {
            try {
                track.release();
            } catch (RuntimeException ignored) {
                Log.w(PlayerActivity.TAG, "audio release failed");
            }
            track = null;
        }
    }

    @Override public void close() {
        retireTrack();
        try {
            if (manager != null) manager.abandonAudioFocusRequest(request);
        } catch (RuntimeException ignored) {
            Log.w(PlayerActivity.TAG, "audio focus release failed");
        }
    }
}
