package org.skyfoundation.player;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.util.Arrays;

/** Negative vectors for the host observer. No cartridge or JNI session needed. */
public final class EngineResumeIntegrityCheck {
    private static void reject(byte[] input) {
        try {
            EngineResumeGeneration.validate(input);
        } catch (AssertionError expected) { return; }
        throw new AssertionError("corrupt generation accepted");
    }

    public static void main(String[] args) {
        byte[] raw = new byte[EngineResumeGeneration.SIZE];
        ByteBuffer data = ByteBuffer.wrap(raw).order(ByteOrder.LITTLE_ENDIAN);
        for (int base : new int[]{0,0xc800,0x1ea00}) {
            data.putInt(base, 1);
            data.putInt(base+4, -1);
            data.putInt(base+8, 2);
        }
        // Each aligned sum wraps exactly once. The quick region is empty.
        EngineResumeGeneration.validate(raw);
        reject(Arrays.copyOf(raw,raw.length-1));
        reject(new byte[raw.length]);
        for (int offset : new int[]{4,0xc804,0x19004,0x1ea04}) {
            byte[] mutation = raw.clone();
            mutation[offset] ^= 1;
            reject(mutation);
        }
        // Both normal records remain arithmetically valid, but no longer agree.
        data.putInt(0xc800,2);
        data.putInt(0xc808,3);
        reject(raw);
        System.out.println("PASS integrity=1 rejected=7");
    }
}
