package org.skyfoundation.player;

import android.content.Context;
import android.media.AudioAttributes;
import android.media.AudioDeviceInfo;
import android.media.AudioFormat;
import android.media.AudioManager;
import android.media.AudioRouting;
import android.media.AudioTrack;
import android.os.Handler;
import android.os.Looper;
import java.lang.management.ManagementFactory;
import java.lang.management.ThreadMXBean;
import java.util.Arrays;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import org.junit.After;
import org.junit.Before;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.RuntimeEnvironment;
import org.robolectric.annotation.Config;
import org.robolectric.annotation.Implementation;
import org.robolectric.annotation.Implements;
import org.robolectric.annotation.LooperMode;
import org.robolectric.annotation.internal.DoNotInstrument;
import org.robolectric.shadow.api.Shadow;
import org.robolectric.shadows.AudioDeviceInfoBuilder;
import org.robolectric.shadows.ShadowAudioManager;
import org.robolectric.shadows.ShadowAudioTrack;
import org.robolectric.shadows.ShadowLog;
import org.robolectric.util.ReflectionHelpers;
import static org.junit.Assert.*;
import static org.robolectric.Shadows.shadowOf;

/** Pure JVM. Never launch an Activity, create a window, or play an audio sample. */
@RunWith(RobolectricTestRunner.class)
@LooperMode(LooperMode.Mode.PAUSED)
@Config(sdk=35, manifest=Config.NONE, shadows={AudioFocusCheck.Track.class, AudioFocusCheck.Manager.class})
public final class AudioFocusCheck {
    private static final short[] SILENCE = new short[2048];
    private Context context;
    private AudioManager manager;
    private int volume;

    // Keep host timing separate from Robolectric's paused Android clock.
    @DoNotInstrument
    static final class HostClock {
        static long now() { return System.nanoTime(); }
    }

    // Freeze only the synthetic replacement, after construction and before
    // publication. Never sleep while holding the player's monitor.
    private static final class Gate {
        final CountDownLatch opening = new CountDownLatch(1);
        final CountDownLatch proceed = new CountDownLatch(1);
        final CountDownLatch released = new CountDownLatch(1);
        volatile Track candidate;
        volatile boolean timeout;
    }

    private static volatile Gate openingGate;

    @Implements(AudioManager.class)
    public static final class Manager extends ShadowAudioManager {
        int requests, abandoned;
        @Implementation @Override protected int requestAudioFocus(android.media.AudioFocusRequest request) {
            requests++;
            return super.requestAudioFocus(request);
        }
        @Implementation @Override protected int abandonAudioFocusRequest(android.media.AudioFocusRequest request) {
            abandoned++;
            return super.abandonAudioFocusRequest(request);
        }
        @Implementation @Override protected void setStreamVolume(int stream, int index, int flags) {
            throw new AssertionError("system volume change attempted");
        }
        @Implementation @Override protected void adjustStreamVolume(int stream, int direction, int flags) {
            throw new AssertionError("system volume adjustment attempted");
        }
    }

    @Implements(AudioTrack.class)
    public static final class Track extends ShadowAudioTrack {
        int offered, sent, writes, plays, pauses, flushes, releases;
        int next = Integer.MAX_VALUE;
        boolean playing, pauseFailure, metricsFailure;
        AudioRouting.OnRoutingChangedListener registration;
        @Implementation @Override protected void addOnRoutingChangedListener(
                AudioRouting.OnRoutingChangedListener listener, Handler handler) {
            registration = listener;
            super.addOnRoutingChangedListener(listener,handler);
            Gate gate = openingGate;
            if (gate != null) {
                gate.candidate=this;
                gate.opening.countDown();
                try {
                    if (!gate.proceed.await(2,TimeUnit.SECONDS)) gate.timeout=true;
                } catch (InterruptedException interrupted) {
                    gate.timeout=true;
                    Thread.currentThread().interrupt();
                }
            }
        }
        @Implementation protected int write(short[] pcm, int offset, int count, int mode) {
            assertEquals(AudioTrack.WRITE_NON_BLOCKING, mode);
            assertEquals(0, releases);
            assertEquals(0, count & 1);
            for (int i=offset; i<offset+count; i++) assertEquals(0, pcm[i]);
            offered = count;
            writes++;
            int accepted = Math.min(next, count);
            next = Integer.MAX_VALUE;
            if (accepted > 0) sent += accepted;
            return accepted;
        }
        @Implementation @Override protected void play() {
            assertTrue(sent > 0);
            assertEquals(0, releases);
            plays++;
            playing = true;
        }
        @Implementation protected int getPlayState() {
            return playing ? AudioTrack.PLAYSTATE_PLAYING : AudioTrack.PLAYSTATE_PAUSED;
        }
        @Implementation protected void pause() {
            if (pauseFailure) throw new IllegalStateException("synthetic disconnect");
            pauses++;
            playing = false;
        }
        @Implementation @Override protected void flush() { flushes++; }
        @Implementation protected void release() {
            releases++;
            playing = false;
            Gate gate = openingGate;
            if (gate != null && gate.candidate==this) gate.released.countDown();
        }
        @Implementation protected int getUnderrunCount() {
            if (metricsFailure) throw new IllegalStateException("synthetic metrics failure");
            return 7;
        }
        @Implementation protected int getBufferSizeInFrames() { return 2048; }
        @Implementation protected int getBufferCapacityInFrames() { return 2048; }
        @Implementation protected int getStartThresholdInFrames() { return 1024; }
    }

    @Before public void setup() {
        context = RuntimeEnvironment.getApplication();
        manager = context.getSystemService(AudioManager.class);
        assertTrue(shadowOf(manager) instanceof Manager);
        volume = manager.getStreamVolume(AudioManager.STREAM_MUSIC);
        ShadowAudioTrack.setMinBufferSize(4096);
        shadowOf(manager).setNextFocusRequestResponse(AudioManager.AUDIOFOCUS_REQUEST_GRANTED);
    }

    private static void drain() { shadowOf(Looper.getMainLooper()).idle(); }
    private Manager focusManager() { return (Manager) shadowOf(manager); }

    @After public void cleanup() {
        drain();
        assertEquals(volume, manager.getStreamVolume(AudioManager.STREAM_MUSIC));
    }

    private static AudioTrack current(PlayerAudio output) {
        synchronized (output) { return ReflectionHelpers.getField(output, "track"); }
    }

    private static Track track(PlayerAudio output) {
        AudioTrack current = current(output);
        assertNotNull(current);
        return Shadow.extract(current);
    }
    private static PlayerPcmQueue queue(PlayerAudio output) {
        return ReflectionHelpers.getField(output, "queue");
    }
    private AudioManager.OnAudioFocusChangeListener listener() {
        ShadowAudioManager.AudioFocusRequest request=shadowOf(manager).getLastAudioFocusRequest();
        assertNotNull(request);
        assertEquals(AudioManager.AUDIOFOCUS_GAIN, request.audioFocusRequest.getFocusGain());
        assertTrue(request.audioFocusRequest.willPauseWhenDucked());
        assertEquals(AudioAttributes.USAGE_GAME, request.audioFocusRequest.getAudioAttributes().getUsage());
        assertNotNull(request.listener);
        return request.listener;
    }

    @Test public void partialTransferIsPurgedOnTransientLossAndDucking() {
        for (int profile : new int[]{0,1,2}) try (PlayerAudio output = new PlayerAudio(context,profile)) {
            Track device=track(output);
            AudioTrack created=current(output);
            assertEquals(profile==0?32768:48000,created.getSampleRate());
            assertEquals(2,created.getChannelCount());
            assertEquals(AudioFormat.ENCODING_PCM_16BIT,created.getAudioFormat());
            PlayerPcmQueue queue=queue(output);
            AudioManager.OnAudioFocusChangeListener focus=listener();
            for (int change : new int[]{AudioManager.AUDIOFOCUS_LOSS_TRANSIENT,
                    AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK}) {
                device.next=6;
                output.submit(SILENCE,17);
                assertEquals(14,queue.pending());
                assertTrue(device.playing);
                int writes=device.writes;
                focus.onAudioFocusChange(change);
                assertFalse(device.playing);
                assertEquals(0,queue.pending());
                output.submit(SILENCE,45);
                assertEquals(writes,device.writes);
                focus.onAudioFocusChange(AudioManager.AUDIOFOCUS_GAIN);
                output.submit(SILENCE,11);
                assertEquals(22,device.offered);
                assertTrue(device.playing);
            }
            assertEquals(2,device.pauses);
            assertEquals(2,device.flushes);
            assertEquals(28,queue.cleared());
            assertEquals(2,queue.partial());
        }
    }

    @Test public void permanentLossDoesNotAcceptALateGain() {
        try (PlayerAudio output = new PlayerAudio(context,1)) {
            Track original=track(output);
            AudioManager.OnAudioFocusChangeListener focus=listener();
            output.submit(SILENCE,12);
            focus.onAudioFocusChange(AudioManager.AUDIOFOCUS_LOSS);
            drain();
            focus.onAudioFocusChange(AudioManager.AUDIOFOCUS_GAIN);
            output.submit(SILENCE,6);
            assertEquals("a stale gain revived the lost request",1, original.writes);
        }
    }

    @Test public void reroutingCannotSendAPreviousRoutesTail() {
        ShadowAudioTrack.setRoutedDevice(AudioDeviceInfoBuilder.newBuilder()
                .setType(AudioDeviceInfo.TYPE_BUILTIN_SPEAKER).build());
        try (PlayerAudio output = new PlayerAudio(context,1)) {
            drain();
            Track original=track(output);
            original.next=4;
            output.submit(SILENCE,21);
            assertEquals(19,queue(output).pending());
            ShadowAudioTrack.setRoutedDevice(AudioDeviceInfoBuilder.newBuilder()
                    .setType(AudioDeviceInfo.TYPE_WIRED_HEADPHONES).build());
            drain();
            output.submit(SILENCE,5);
            assertSame(original,track(output));
            assertEquals("queued tail crossed the route change",10,track(output).offered);
            assertEquals(19,queue(output).cleared());
            assertTrue(original.playing);
            assertEquals(1,focusManager().requests);
        }
    }

    @Test public void duplicateRouteNotificationsPreservePendingFrames() {
        ShadowAudioTrack.setRoutedDevice(AudioDeviceInfoBuilder.newBuilder()
                .setType(AudioDeviceInfo.TYPE_BUILTIN_SPEAKER).build());
        try (PlayerAudio output=new PlayerAudio(context,1)) {
            drain();
            Track device=track(output);
            device.next=6;
            output.submit(SILENCE,17);
            int prior=device.flushes;
            for (int i=0;i<5;i++) device.registration.onRoutingChanged(current(output));
            drain();
            assertEquals(14,queue(output).pending());
            assertEquals(prior,device.flushes);
            assertTrue(device.playing);
            output.submit(SILENCE,2);
            assertEquals(32,device.offered);
            assertEquals(0,queue(output).pending());
        }
    }

    @Test public void transferLogReportsFramesAndUnavailableCounters() {
        for (boolean failure:new boolean[]{false,true}) {
            ShadowLog.clear();
            try (PlayerAudio output=new PlayerAudio(context,2)) {
                Track device=track(output);
                device.metricsFailure=failure;
                device.next=12;
                output.submit(SILENCE,20);
                device.next=0;
                output.submit(SILENCE,20);
            }
            drain();
            String counters="audio writes=2 partial=1 zero=1 underruns="+(failure?-1:7)
                    +" offered=40 accepted=6 peak=34 remaining=34 dropped=0 cleared=34"
                    +(failure?" capacity=-1 size=-1 threshold=-1"
                             :" capacity=2048 size=2048 threshold=1024");
            long matches=ShadowLog.getLogsForTag(PlayerActivity.TAG).stream()
                    .filter(entry -> entry.msg.equals(counters)).count();
            assertEquals(1,matches);
        }
    }

    @Test public void routeDuringInterruptionCannotRestartUntilFocusReturns() {
        try (PlayerAudio output=new PlayerAudio(context,0)) {
            Track device=track(output);
            AudioManager.OnAudioFocusChangeListener focus=listener();
            for (int i=0;i<20;i++) {
                device.next=0;
                output.submit(SILENCE,548);
                assertEquals(548,queue(output).pending());
                focus.onAudioFocusChange(AudioManager.AUDIOFOCUS_LOSS_TRANSIENT);
                ShadowAudioTrack.setRoutedDevice(AudioDeviceInfoBuilder.newBuilder().setType(
                        i%2==0?AudioDeviceInfo.TYPE_WIRED_HEADPHONES:AudioDeviceInfo.TYPE_BUILTIN_SPEAKER).build());
                drain();
                int calls=device.writes;
                output.submit(SILENCE,548);
                assertEquals(calls,device.writes);
                assertFalse(device.playing);
                assertEquals(0,queue(output).pending());
                focus.onAudioFocusChange(AudioManager.AUDIOFOCUS_GAIN);
                output.submit(SILENCE,547);
                assertEquals(1094,device.offered);
                assertTrue(device.playing);
            }
            assertEquals(40,device.writes);
            assertEquals(10960,queue(output).cleared());
            assertEquals(10940,queue(output).accepted());
            assertEquals(548,queue(output).peak());
            assertEquals(0,queue(output).dropped());
            System.out.println("routes=20 writes="+device.writes+" peak="+queue(output).peak()
                    +" cleared="+queue(output).cleared()+" accepted="+queue(output).accepted()
                    +" dropped="+queue(output).dropped());
        }
    }

    @Test public void fullMinuteOfGuestStepsKeepsStereoAccountingAcrossShortTransfers() {
        final long bus=33_513_982, ticks=560_190;
        final int steps=(int)(60*bus/ticks);
        ThreadMXBean clock=ManagementFactory.getThreadMXBean();
        boolean measurable=clock.isCurrentThreadCpuTimeSupported() && clock.isThreadCpuTimeEnabled();
        long[] times=new long[steps];
        long generated=0;
        try (PlayerAudio output=new PlayerAudio(context,1)) {
            Track device=track(output);
            assertEquals(48000,current(output).getSampleRate());
            PlayerPcmQueue state=queue(output);
            long cpuStart=measurable ? clock.getCurrentThreadCpuTime() : 0;
            for(int i=1;i<=steps;i++) {
                long due=i*ticks*48_000/bus;
                int incoming=(int)(due-generated);
                assertTrue(incoming==802 || incoming==803);
                if(i%90==0) device.next=0;
                if(i%90==1) device.next=400;
                long start=HostClock.now();
                output.submit(SILENCE,incoming);
                times[i-1]=HostClock.now()-start;
                generated=due;
                assertEquals(generated,state.accepted()+state.pending());
                assertEquals(state.accepted()*2,device.sent);
            }
            assertEquals(steps,state.writes());
            assertEquals(steps/90,state.zero());
            assertEquals(1+steps/90,state.partial());
            assertEquals(0,state.pending());
            assertEquals(0,state.dropped());
            assertEquals(1,device.plays);
            Arrays.sort(times);
            long cpu=measurable ? clock.getCurrentThreadCpuTime()-cpuStart : -1;
            long p99=times[(steps*99+99)/100-1];
            System.out.println("guest_steps="+steps+" offered="+generated+" writes="+state.writes()
                    +" partial="+state.partial()+" zero="+state.zero()+" peak="+state.peak()
                    +" accepted="+state.accepted()+" wall_p99_ns="+p99+" batch_cpu_ns="+cpu);
        }
    }

    @Test public void suspendedOrClosedOutputCannotReviveAfterTwentyReactivations() {
        for (int i=0; i<20; i++) {
            int profile=i%3;
            PlayerAudio old=new PlayerAudio(context,profile);
            Track retired=track(old);
            AudioManager.OnAudioFocusChangeListener stale=listener();
            retired.next=0;
            old.submit(SILENCE,802);
            assertEquals(802,queue(old).pending());
            assertEquals(0,retired.plays);
            old.suspend();
            assertEquals(0,queue(old).pending());
            stale.onAudioFocusChange(AudioManager.AUDIOFOCUS_GAIN);
            old.submit(SILENCE,4);
            assertEquals(1,retired.writes);
            old.close();
            old.close();
            drain();
            assertEquals(1,retired.releases);
            try (PlayerAudio current=new PlayerAudio(context,profile)) {
                Track replacement=track(current);
                assertNotSame(retired,replacement);
                assertNotSame(stale,listener());
                stale.onAudioFocusChange(AudioManager.AUDIOFOCUS_GAIN);
                stale.onAudioFocusChange(AudioManager.AUDIOFOCUS_LOSS);
                old.submit(SILENCE,99);
                current.submit(SILENCE,6);
                assertEquals(1,retired.writes);
                assertEquals(12,replacement.offered);
                assertTrue(replacement.playing);
                assertEquals(0,queue(current).pending());
            }
        }
        drain();
        assertEquals(40,focusManager().requests);
        assertEquals(40,focusManager().abandoned);
    }

    @Test public void missingOutputOrDeniedRequestNeverWritesOrAbandonsSomeoneElsesFocus() {
        ShadowAudioTrack.setMinBufferSize(AudioTrack.ERROR_BAD_VALUE);
        try (PlayerAudio unavailable=new PlayerAudio(context,0)) {
            unavailable.submit(SILENCE,547);
            assertEquals(0,focusManager().requests);
            assertEquals(0,queue(unavailable).writes());
        }
        ShadowAudioTrack.setMinBufferSize(8192);
        focusManager().setNextFocusRequestResponse(AudioManager.AUDIOFOCUS_REQUEST_FAILED);
        try (PlayerAudio denied=new PlayerAudio(context,1)) {
            listener().onAudioFocusChange(AudioManager.AUDIOFOCUS_GAIN);
            denied.submit(SILENCE,803);
            assertEquals(0,queue(denied).writes());
            denied.suspend();
        }
        drain();
        assertEquals(1,focusManager().requests);
        assertEquals(0,focusManager().abandoned);
    }

    @Test public void disconnectedWriteRetiresOnlyItsOwnGeneration() {
        PlayerAudio old=new PlayerAudio(context,1);
        AudioManager.OnAudioFocusChangeListener stale=listener();
        Track dead=track(old);
        dead.next=8;
        old.submit(SILENCE,10);
        assertEquals(6,queue(old).pending());
        dead.next=AudioTrack.ERROR_DEAD_OBJECT;
        old.submit(SILENCE,2);
        assertEquals(0,queue(old).pending());
        old.close();
        // The asynchronous cleanup from the failed generation can arrive
        // after another foreground output has been created.
        try (PlayerAudio current=new PlayerAudio(context,1)) {
            Track active=track(current);
            drain();
            stale.onAudioFocusChange(AudioManager.AUDIOFOCUS_GAIN);
            old.submit(SILENCE,2);
            assertEquals(2,dead.writes);
            assertEquals(1,dead.releases);
            assertEquals(0,active.releases);
            current.submit(SILENCE,9);
            assertEquals(18,active.offered);
            assertTrue(active.playing);
        }
        drain();
        assertEquals(2,focusManager().abandoned);
    }

    @Test public void pauseFailureCannotLeaveAnyAudioAfterDeferredCleanup() {
        try (PlayerAudio output=new PlayerAudio(context,2)) {
            Track device=track(output);
            device.pauseFailure=true;
            device.next=6;
            output.submit(SILENCE,12);
            AudioManager.OnAudioFocusChangeListener focus=listener();
            focus.onAudioFocusChange(AudioManager.AUDIOFOCUS_LOSS_TRANSIENT);
            focus.onAudioFocusChange(AudioManager.AUDIOFOCUS_GAIN);
            output.submit(SILENCE,8);
            drain();
            assertEquals(0,queue(output).pending());
            assertEquals(1,device.releases);
            assertEquals(1,device.writes);
            assertFalse(device.playing);
        }
    }

    private static AudioTrack replacement(PlayerAudio output, AudioTrack retired) throws Exception {
        for (int i=0;i<200;i++) {
            shadowOf(Looper.getMainLooper()).idleFor(10, TimeUnit.MILLISECONDS);
            AudioTrack track=current(output);
            if (track!=null && track!=retired) return track;
            Thread.sleep(10);
        }
        throw new AssertionError("no replacement after disconnection");
    }

    @Test public void replaceOnceWithoutRequestingFocusOrAcceptingStaleRoutes() throws Exception {
        try (PlayerAudio output=new PlayerAudio(context,0)) {
            AudioTrack first=current(output);
            Track retired=track(output);
            retired.next=4;
            output.submit(SILENCE,18);
            retired.next=AudioTrack.ERROR_DEAD_OBJECT;
            output.submit(SILENCE,7);
            assertEquals(0,queue(output).pending());
            AudioTrack second=replacement(output,first);
            assertEquals(32768,second.getSampleRate());
            Track active=track(output);
            assertEquals(1,retired.releases);
            assertEquals(1,focusManager().requests);
            assertEquals(0,focusManager().abandoned);
            active.next=6;
            output.submit(SILENCE,11);
            assertEquals(22,active.offered);
            assertEquals(8,queue(output).pending());
            assertNotNull(retired.registration);
            retired.registration.onRoutingChanged(first);
            drain();
            assertEquals(8,queue(output).pending());
            assertTrue(active.playing);
            active.next=AudioTrack.ERROR_DEAD_OBJECT;
            output.submit(SILENCE,4);
            drain();
            assertEquals(0,queue(output).pending());
            assertEquals(1,active.releases);
            assertNull(current(output));
            output.submit(SILENCE,10);
            assertEquals(2,active.writes);
        }
        drain();
        assertEquals(1,focusManager().requests);
        assertEquals(1,focusManager().abandoned);
    }

    @Test public void lossWhileDisconnectedCannotStartAnotherTrack() {
        try (PlayerAudio output=new PlayerAudio(context,1)) {
            AudioManager.OnAudioFocusChangeListener focus=listener();
            Track first=track(output);
            first.next=AudioTrack.ERROR_DEAD_OBJECT;
            output.submit(SILENCE,42);
            focus.onAudioFocusChange(AudioManager.AUDIOFOCUS_LOSS);
            drain();
            focus.onAudioFocusChange(AudioManager.AUDIOFOCUS_GAIN);
            output.submit(SILENCE,42);
            assertEquals(1,first.writes);
            assertEquals(1,first.releases);
            assertNull(current(output));
        }
        drain();
        assertEquals(1,focusManager().requests);
        assertEquals(1,focusManager().abandoned);
    }

    @Test public void closeOrPermanentLossDuringReplacementDisposesTheUnpublishedTrack() throws Exception {
        for (boolean close:new boolean[]{true,false}) {
            PlayerAudio output = new PlayerAudio(context,1);
            AudioManager.OnAudioFocusChangeListener focus=listener();
            Track old=track(output);
            Gate gate=new Gate();
            openingGate=gate;
            try {
                old.next=AudioTrack.ERROR_DEAD_OBJECT;
                output.submit(SILENCE,16);
                drain();
                assertTrue(gate.opening.await(2,TimeUnit.SECONDS));
                assertEquals(1,old.releases);
                if (close) output.close();
                else focus.onAudioFocusChange(AudioManager.AUDIOFOCUS_LOSS);
                focus.onAudioFocusChange(AudioManager.AUDIOFOCUS_GAIN);
                gate.proceed.countDown();
                assertTrue(gate.released.await(2,TimeUnit.SECONDS));
                drain();
                output.submit(SILENCE,17);
                assertFalse(gate.timeout);
                assertNull(current(output));
                assertEquals(0,gate.candidate.writes);
                assertEquals(1,gate.candidate.releases);
            } finally {
                gate.proceed.countDown();
                openingGate=null;
                output.close();
                drain();
            }
        }
        assertEquals(2,focusManager().requests);
        assertEquals(2,focusManager().abandoned);
    }

    @Test public void unavailableReplacementGivesUpFocusWithoutAnotherSubmission() throws Exception {
        try (PlayerAudio output=new PlayerAudio(context,1)) {
            Track dead=track(output);
            ShadowAudioTrack.setMinBufferSize(AudioTrack.ERROR_BAD_VALUE);
            dead.next=AudioTrack.ERROR_DEAD_OBJECT;
            output.submit(SILENCE,802);
            for (int i=0;i<200 && focusManager().abandoned==0;i++) {
                drain();
                Thread.sleep(10);
            }
            assertEquals(1,focusManager().abandoned);
            output.submit(SILENCE,803);
            assertEquals(1,dead.writes);
            assertEquals(1,dead.releases);
            assertNull(current(output));
            assertEquals(0,queue(output).pending());
        }
        assertEquals(1,focusManager().requests);
    }
}
