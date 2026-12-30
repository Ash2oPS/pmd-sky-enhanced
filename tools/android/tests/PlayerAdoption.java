package org.skyfoundation.player;

import java.io.File;

/** Local administration only. No Activity, input events or live engine steps. */
public final class PlayerAdoption {
    private static native int check(long generation, int mode);

    private PlayerAdoption() { }

    public static void main(String[] args) throws Exception {
        if (args.length != 3 || !args[0].matches("cache/sky-adopt-[0-9a-f]{16}/bridge[.]so"))
            throw new IllegalArgumentException("Expected private bridge, generation and operation");
        int mode;
        switch (args[2]) {
            case "stage-rehearsal": mode = 0; break;
            case "check-rehearsal": mode = 1; break;
            case "adopt-current": mode = 2; break;
            case "check-current": mode = 3; break;
            default: throw new IllegalArgumentException("Unknown operation");
        }
        File lib = new File("/data/user/0/org.skyfoundation.player.preview", args[0]);
        if (!lib.isFile() || !lib.equals(lib.getCanonicalFile()))
            throw new IllegalStateException("Missing private bridge");
        System.load(lib.getPath());
        int result = check(Long.parseLong(args[1]), mode);
        if (result != 0) throw new IllegalStateException("Save adoption refused (" + result + ")");
        System.out.println("PASS mode=" + mode + " main=1 source=" + args[1] + " steps=0");
    }
}
