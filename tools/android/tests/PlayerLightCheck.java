package org.skyfoundation.player;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.IntBuffer;
import java.util.HashSet;
import java.util.Set;
import java.util.zip.CRC32;

/** Host checks for the relief packet contract. No GL context or cartridge required. */
public final class PlayerLightCheck {
    private static void check(boolean ok) {
        if (!ok) throw new AssertionError("Unexpected dungeon light contract");
    }

    private static void packet() {
        int h = 16 + 649 * 512 + 11;
        int[] words = new int[h + 5];
        check(PlayerLightLayer.profile(words) == 0);
        words[h + 1] = Float.floatToIntBits(.5f);
        words[h + 2] = Float.floatToIntBits(1f);
        words[h + 3] = 7;
        words[h + 4] = 359;
        for (int kind = 0; kind < 6; ++kind) {
            words[12] = kind;
            for (int i = 1; i <= 228; ++i) {
                words[h] = i;
                check(PlayerLightLayer.profile(words) == ((kind & 1) == 0 ? i : 0));
            }
        }
        words[12] = 0;
        int nan = Float.floatToIntBits(Float.NaN);
        int infinity = Float.floatToIntBits(Float.POSITIVE_INFINITY);
        for (int[] bad : new int[][] {
                {0, 0}, {0, -1}, {0, 229}, {1, nan}, {1, infinity}, {1, Float.floatToIntBits(-1f)},
                {2, nan}, {2, Float.floatToIntBits(1.01f)}, {3, -1}, {3, 8}, {4, 360}, {4, -1}
        }) {
            int k = h + bad[0], saved = words[k];
            words[k] = bad[1];
            check(PlayerLightLayer.profile(words) == 0);
            words[k] = saved;
        }
    }

    private static void catalogue() {
        Set<String> used = new HashSet<>();
        int still = 0;
        for (int i = 1; i <= 228; i++) {
            String body = PlayerLightShaders.formula(i);
            String fragment = PlayerLightShaders.fragment(i);
            check(fragment.equals(PlayerLightShaders.fragment(PlayerLightShaders.programKey(i))));
            check(fragment.startsWith("#version 300 es\n") && fragment.contains(body));
            check(fragment.indexOf("void main()") == fragment.lastIndexOf("void main()"));
            check(fragment.contains("void main()") && !fragment.contains("// ARTIST"));
            // Two consecutive themes in the frozen forest share the same
            // band of light. Their depths and solar bearings differ.
            check(used.add(body) || (i == 37 && body.equals(PlayerLightShaders.formula(36))));
            if (PlayerLightShaders.materialTime(i, 2f) == 0f) ++still;
        }
        check(still == 27);
        check(PlayerLightShaders.materialTime(0, 2f) == 2f);
        check(PlayerLightShaders.materialTime(188, 2f) == .72f);
        check(PlayerLightShaders.materialTime(189, 2f) == 1.36f);
        for (int bad : new int[] {0, -1, 229}) {
            try {
                PlayerLightShaders.fragment(bad);
                throw new AssertionError("Accepted invalid light");
            } catch (IllegalArgumentException expected) { }
        }
    }

    private static void timing() {
        check(PlayerLightLayer.entryWeight(0, 1) == 1f);
        for (int age = 0; age < 12; age++) {
            float weight = Math.min(1f, (age + 1) / 8f);
            check(PlayerLightLayer.entryWeight(8, 8 + age) == weight);
            check(PlayerLightLayer.entryWeight(3599998, (3599997 + age) % 3600000 + 1) == weight);
        }
        check(PlayerLightLayer.entryWeight(200, 30) == 1f);
    }

    private static void noise() {
        int bytes = 256 * 256 * 4;
        ByteBuffer backing = ByteBuffer.allocate(bytes + 4).order(ByteOrder.LITTLE_ENDIAN);
        IntBuffer v = backing.asIntBuffer();
        for (int k = 0; k < 2; k++) {
            v.position(1);
            v.limit(1);
            PlayerLightNoise.fill(v);
            check(v.position() == 0 && v.remaining() == bytes / 4);
            CRC32 crc = new CRC32();
            crc.update(backing.array(), 0, bytes);
            check(crc.getValue() == 0xdb6f8766L);
            check(backing.getInt(bytes) == 0);
        }
    }

    public static void main(String[] args) {
        packet();
        catalogue();
        timing();
        noise();
        System.out.println("PASS relief lighting, 228 profiles, packet, transitions and texture");
    }
}
