package org.skyfoundation.player;

/** Host-only profile selection and stereo block bounds. No Android device required. */
public final class PlayerAudioProfileCheck {
    private PlayerAudioProfileCheck() { }

    private static void check(String request, String stored, int expected, int rate) {
        int id = PlayerAudio.Profile.id(PlayerAudio.Profile.select(request, stored));
        if (id != expected || PlayerAudio.Profile.rate(id) != rate) {
            throw new AssertionError("Unexpected audio profile");
        }
        PlayerPcmQueue queue = new PlayerPcmQueue();
        short[] samples = new short[2048];
        long phase = 0;
        for (int step = 0; step < 1000; step++) {
            phase += 560190L * rate;
            int frames = (int) (phase / 33513982);
            phase %= 33513982;
            if (queue.submit(samples, frames, (data, shorts) -> shorts) != 2 * frames) {
                throw new AssertionError("Incomplete stereo block");
            }
        }
    }

    public static void main(String[] args) {
        check(null, null, 1, 48000);
        check("original", "enhanced+", 0, 32768);
        check("enhanced", "original", 1, 48000);
        check("enhanced+", "enhanced", 2, 48000);
        check(null, "enhanced+", 2, 48000);
        check("invalid", "original", 0, 32768);
        check("invalid", "invalid", 1, 48000);
        System.out.println("PASS audio profiles");
    }
}
