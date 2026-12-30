package org.skyfoundation.player;

import static org.skyfoundation.player.DisplaysHostCheck.require;
import static org.skyfoundation.player.PlayerSaves.*;

import java.nio.channels.FileChannel;
import java.nio.channels.FileLock;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.util.Arrays;
import java.util.concurrent.FutureTask;

/** Real JNI on Windows. The supplied cartridge and verified lab save are
 * read-only. Only a fresh application root under the runner may be opened. */
public final class SelectionJniCheck {
    private static final String ONE = "g00000000000000000001";
    private static final int[] pixels = new int[CAPACITY];
    private static long handle;

    private static void send(int code, int a, int b, String name, boolean single, int expected) {
        int status = PlayerActivity.choose(handle, code, a, b, name, single, 60, pixels);
        require(status == expected, "command " + code + " returned " + status + " expected " + expected);
    }

    private static void steps(int... commands) {
        for (int code : commands) send(code, 0, 0, null, false, STAY);
    }

    private static String label() {
        require(pixels[0] > 0 && pixels[0] <= 24, "missing edit label");
        return new String(pixels, 1, pixels[0]);
    }

    private static void menu(Path root) {
        long old = handle;
        handle = PlayerActivity.openMenu(root.toString(), 1);
        require(handle > old && PlayerActivity.atMenu(handle) < 0, "selection handle");
        PlayerActivity.close(old);
        require(PlayerActivity.poll(handle, 0) < 0 && PlayerActivity.audio(handle, 0) < 0
                && PlayerActivity.flush(handle, 0) < 0, "guest opened before a choice");
        require(PlayerActivity.open(root.toString(), 1) == 0
                && PlayerActivity.openMenu(root.toString(), 1) == 0, "second session");
        steps(DRAW);
    }

    private static void invalidCalls() throws Exception {
        int previous = Arrays.hashCode(pixels);
        send(-1, 0, 0, null, false, -1);
        send(TAP, -1, 0, null, false, -1);
        send(TAP, 0, WIDTH * HEIGHT, null, false, -1);
        send(RENAME, 0, 0, null, false, -1);
        send(SCROLL, 4, 0, null, false, -1);
        send(CONFIRM, 0, 0, "stale", false, -1);
        require(PlayerActivity.choose(handle, NEW, 0, 0, null, true, 0, new int[10]) < 0,
                "short output accepted");
        require(PlayerActivity.choose(handle, NEW, 0, 0, null, true, 0, null) < 0,
                "null output accepted");
        FutureTask<Integer> wrongThread = new FutureTask<>(() ->
                PlayerActivity.choose(handle, CONFIRM, 0, 0, null, true, 0, pixels));
        new Thread(wrongThread).start();
        require(wrongThread.get() < 0, "handle valid on an unrelated thread");
        require(Arrays.hashCode(pixels) == previous, "invalid input changed output");
    }

    private static void replay(Path reference, Path route, boolean resume) throws Exception {
        int[] shots = resume ? new int[]{621,809,930,1088,1270,1588,1865,2100,2500,3050}
                : new int[]{1180};
        int end = resume ? 3050 : 1302;
        DisplaysHostCheck.Replay input = new DisplaysHostCheck.Replay(
                route, reference.resolve("target/evidence/frames"), end);
        PlayerFrame f = new PlayerFrame();
        short[] samples = new short[2048];
        require(PlayerActivity.audio(handle, 1) == 0 && PlayerActivity.atMenu(handle) == 0,
                "guest handoff");
        require(PlayerActivity.poll(handle, 0) == 16715114 * 4, "unstepped guest clock");
        for (int n = 1; n <= end; n++) {
            long now = (n * 560190000000000L + 33513981) / 33513982;
            require((PlayerActivity.poll(handle, now) & 3) == 1, "reservation " + n);
            int notice = n == 2 ? PlayerNotice.REQUEST : 0;
            if (n <= 2) Arrays.fill(f.data, PlayerFrame.HEADER, PlayerFrame.HEADER + 4, 0x12345678);
            int audio = PlayerActivity.frame(handle, input.keys[n], input.x[n], input.y[n], 0, 0, notice,
                    f.panels, samples, f.atlas, f.commands, f.map, f.data);
            require(audio >= 0 && audio <= 1024, "guest frame " + n);
            if (n <= 2) {
                int at = PlayerFrame.HEADER;
                if (notice == 0) require(f.data[at] == 0x12345678, "legacy frame received a suffix");
                else {
                    require(f.data[at] == 0 && f.data[at + 1] == 0 && f.data[at + 2] == 0
                            && f.data[at + 3] == 0x12345678, "bad length or initial notice");
                    f.finish(1, n, 0, 0, 0, true);
                    require(f.noticeStatus == 0 && f.noticeRevision == 0, "unexpected saving state");
                }
            }
            if (Arrays.binarySearch(shots, n) >= 0) input.compareAt(n, f.panels);
            if (!resume && n == 1180) {
                require(PlayerActivity.flush(handle, now) == 0, "menu stop");
                require(PlayerActivity.atMenu(handle) == 1, "menu not recognized after stop");
                require(PlayerActivity.poll(handle, now) > 0, "menu wake");
            }
            if (!resume && (n == 1180 || n == 1268 || n == 1302)) {
                require(PlayerActivity.atMenu(handle) == (n == 1302 ? 0 : 1), "root menu " + n);
            }
        }
        require(PlayerActivity.flush(handle, end * 16715114L) == 0, "flush");
        require(PlayerActivity.atMenu(handle) == 0, "unsafe return after flush");
        PlayerActivity.close(handle);
        require(PlayerActivity.poll(handle, 0) < 0, "stale player");
    }

    private static void fresh(Path root, Path reference, Path route) throws Exception {
        menu(root);
        require(pixels[0] == -1, "unexpected editor");
        int bottom = HEADER + WIDTH * HEIGHT;
        require(Arrays.stream(pixels, HEADER, bottom).distinct().limit(12).count() == 12,
                "empty main drawing");
        require(Arrays.stream(pixels, bottom, CAPACITY).distinct().limit(12).count() == 12,
                "empty detail drawing");
        invalidCalls();
        int hit = 540 * WIDTH + 300;
        send(TAP, hit, 640 * WIDTH + 300, null, false, MISS);
        Arrays.fill(pixels, bottom, CAPACITY, 0x12345678);
        send(DRAW, 0, 0, null, true, STAY);
        require(Arrays.stream(pixels, bottom, CAPACITY).allMatch(p -> p == 0x12345678), "mono write");
        send(TAP, hit, hit + 3, null, true, PLAY);
        send(CONFIRM, 0, 0, null, true, -2);
        replay(reference, route, false);
        menu(root);
        send(BACK, 0, 0, null, true, QUIT);
        send(DRAW, 0, 0, null, false, -2);
    }

    private static boolean unlocked(Path slot) throws Exception {
        try (FileChannel file = FileChannel.open(slot.resolve(".slot.lock"), StandardOpenOption.WRITE);
                FileLock held = file.tryLock()) {
            return held != null;
        }
    }

    static EngineResumeGeneration seed(Path root, Path reference) throws Exception {
        Path legacy = reference.resolve("target/evidence/qa-slot/profiles/local/saves/normal1").resolve(ONE);
        String digest = Files.readString(root.resolve("cartridge/game.sha256")).trim();
        EngineResumeGeneration original = new EngineResumeGeneration(root, reference, digest);
        Path saves = root.resolve("profiles/local/saves");
        Path main = Files.createDirectories(saves.resolve("main").resolve(ONE));
        Path lock = main.getParent().resolve(".slot.lock");
        if (Files.notExists(lock)) Files.createFile(lock);
        Files.copy(legacy.resolve("save.sav"), main.resolve("save.sav"));
        String metadata = Files.readString(legacy.resolve("metadata.json"))
                .replace("\"slot\":\"normal1\"", "\"slot\":\"main\"");
        Files.writeString(main.resolve("metadata.json"), metadata, StandardOpenOption.CREATE_NEW);
        original.check(true);
        return original;
    }

    private static void sleepTransfer() {
        int offset = HEADER + (WIDTH + DETAIL) * HEIGHT;
        require(pixels[FIRST_MS] > 0 && pixels[SECOND_MS] > 0 && pixels[NEW_POSE] == 1,
                "missing initial sleep animation");
        int[] pose = Arrays.copyOfRange(pixels, offset, offset + SLEEP_WORDS);
        require(pixels[NEW_SMILE] == 1 && pixels[SMILE_MS] == 552, "missing portrait delay");
        int x = pixels[SMILE_X], y = pixels[SMILE_Y], w = pixels[SMILE_WIDTH], h = pixels[SMILE_HEIGHT];
        require(x >= 0 && y >= 0 && w > 0 && h > 0 && x + w <= WIDTH && y + h <= HEIGHT
                && w * h <= SMILE_WORDS, "portrait bounds");
        int start = offset + SLEEP_WORDS;
        int[] smiles = Arrays.copyOfRange(pixels, start, start + w * h);
        require(Arrays.stream(smiles).distinct().limit(12).count() == 12, "empty portrait drawing");
        Arrays.fill(pixels, offset, CAPACITY, 0x12345678);
        steps(DRAW);
        require(pixels[NEW_POSE] == 0 && pixels[NEW_SMILE] == 0 && Arrays.stream(pixels, offset, CAPACITY)
                .allMatch(p -> p == 0x12345678), "unchanged pose transferred twice");
        send(DRAW, 0, 0, null, true, STAY);
        require(pixels[FIRST_MS] == 0 && pixels[SECOND_MS] == 0 && pixels[NEW_POSE] == 0,
                "sleep overlay on the selection list");
        send(DETAILS, 0, 0, null, true, STAY);
        int mono = HEADER + WIDTH * HEIGHT;
        require(pixels[SMILE_MS] == 0, "portrait over a single-screen sheet");
        require(pixels[NEW_POSE] == 1 && Arrays.mismatch(pixels, mono, mono + SLEEP_WORDS,
                pose, 0, pose.length) == -1, "wrong or missing single-screen animation");
        send(DETAILS, 0, 0, null, true, STAY);
        require(pixels[FIRST_MS] > 0 && pixels[NEW_POSE] == 0, "profile replaced the same pose");
        send(BACK, 0, 0, null, true, STAY);
        require(pixels[FIRST_MS] == 0, "sleep on closed details");
        require(pixels[NEW_SMILE] == 1 && Arrays.mismatch(pixels, mono, mono + smiles.length,
                smiles, 0, smiles.length) == -1, "wrong or missing single-screen portraits");
        steps(DRAW);
        require(pixels[NEW_POSE] == 1, "secondary did not refresh after visibility change");
    }

    private static void existing(Path root, Path reference, Path route) throws Exception {
        EngineResumeGeneration original = seed(root, reference);
        Path saves = root.resolve("profiles/local/saves");
        Path main = saves.resolve("main").resolve(ONE);
        menu(root);
        sleepTransfer();
        // A separate detail display already shows the team. R must not
        // open a redundant sheet over the primary list in this layout.
        steps(DETAILS, MANAGE, CONFIRM);
        String name = label();
        send(RENAME, 0, 0, "   ", false, STAY);
        require(name.equals(label()), "blank label escaped editing");
        send(RENAME, 0, 0, "a/b", false, STAY);
        require(name.equals(label()), "bad label escaped editing");
        send(RENAME, 0, 0, "a\0b", false, STAY);
        require(name.equals(label()), "embedded NUL escaped editing");
        send(RENAME, 0, 0, "\ud800", false, STAY);
        require(name.equals(label()), "invalid UTF-16 escaped editing");
        int validate = 960 * WIDTH + 300;
        send(TAP, validate, validate + 1, "Écume", false, STAY);
        require(pixels[0] == -1, "rename did not commit");
        steps(MANAGE, CONFIRM);
        require("Écume".equals(label()), "French name did not survive re-open");
        steps(BACK, DOWN, CONFIRM);
        Path copy = saves.resolve("adventure-2").resolve(ONE).resolve("save.sav");
        require(Files.mismatch(main.resolve("save.sav"), copy) == -1, "incorrect duplicate");
        steps(MANAGE, DOWN, DOWN, DOWN, CONFIRM, CONFIRM, BACK);
        steps(MANAGE, CONFIRM);
        require(!"Écume".equals(label()), "default archive action was destructive");
        steps(BACK, DOWN, DOWN, DOWN, CONFIRM, RIGHT, CONFIRM);
        steps(MANAGE, CONFIRM);
        require("Écume".equals(label()), "wrong archive identity");
        steps(BACK, DOWN, DOWN, DOWN, DOWN, CONFIRM, CONFIRM, MANAGE, CONFIRM);
        require(!"Écume".equals(label()), "archive did not return");
        send(RENAME, 0, 0, "Écume", false, STAY);
        original.check(true);
        require(unlocked(main.getParent()) && unlocked(copy.getParent().getParent()), "browsing lock");
        send(CONFIRM, 0, 0, null, false, PLAY);
        require(unlocked(main.getParent()) && !unlocked(copy.getParent().getParent()), "wrong twin");
        replay(reference, route, true);
        original.check(true);
        require(Files.mismatch(main.resolve("save.sav"), copy) == -1, "resume altered the duplicate");
        menu(root);
        steps(MANAGE, CONFIRM);
        require("Écume".equals(label()), "selected duplicate missing");
        steps(BACK, BACK);
        send(NEW, 0, 0, null, false, PLAY);
        require(PlayerActivity.atMenu(handle) == 0, "guest started in a live menu");
        PlayerActivity.close(handle);
        original.check(true);
    }

    // The test branch is the last selected slot. Its existing manual save
    // must still be there after two cold launches of the automatic point.
    private static void automatic(Path root, Path route) throws Exception {
        Path slot = root.resolve("profiles/local/saves/adventure-2");
        Path manual = slot.resolve(ONE).resolve("save.sav");
        Path point = root.resolve("profiles/local/automatic/adventure-2.1.auto");
        byte[] before = Files.readAllBytes(manual);
        DisplaysHostCheck.Replay human = new DisplaysHostCheck.Replay(route, root, 6650);
        menu(root);
        send(CONFIRM, 0, 0, null, false, PLAY);
        require(!unlocked(slot), "wrong initial slot");
        int[] first = null;
        byte[] confirmed = null;
        for (int pass = 0; pass <= 3; pass++) {
            if (pass > 0) {
                menu(root);
                steps(CONFIRM);
                require(unlocked(slot), "version list consumed a point");
                if (pass == 3) steps(DOWN);
                send(CONFIRM, 0, 0, null, false, PLAY);
                require(!unlocked(slot), "wrong slot after choice");
            }
            PlayerFrame f = new PlayerFrame();
            short[] samples = new short[2048];
            boolean writing = false, saved = false;
            require(PlayerActivity.poll(handle, 0) == 16715114 * 4, "fresh clock");
            int end = pass == 0 ? 6650 : 1100;
            long now = 0;
            for (int n = 1; n <= end; ++n) {
                now = (n * 560190000000000L + 33513981) / 33513982;
                require((PlayerActivity.poll(handle, now) & 3) == 1, "reservation " + n);
                int flags = PlayerFrame.EXTEND | PlayerFrame.READ_WINDOWS | PlayerNotice.REQUEST;
                int audio = PlayerActivity.frame(handle, pass == 0 ? human.keys[n] : 0,
                        pass == 0 ? human.x[n] : -1, pass == 0 ? human.y[n] : -1,
                        WIDTH, HEIGHT, flags, f.panels, samples, f.atlas, f.commands, f.map, f.data);
                require(audio >= 0 && audio <= 1024, "frame " + n);
                f.finish(1, n, 0, WIDTH, HEIGHT, true);
                if (pass != 0) require(f.noticeRevision == 0, "load generated another auto");
                if (f.noticeStatus == PlayerNotice.SAVING) writing = true;
                if (f.noticeStatus == PlayerNotice.SAVED) {
                    if (!saved) require(writing && Files.isRegularFile(point), "premature receipt");
                    saved = true;
                }
                require(f.noticeStatus != PlayerNotice.FAILED, "rejected native data");
            }
            require(PlayerActivity.flush(handle, now) == 0, "autosave flush");
            require(PlayerActivity.atMenu(handle) == 0, "guest did not leave the menu");
            PlayerActivity.close(handle);
            require(unlocked(slot) && Arrays.equals(Files.readAllBytes(manual), before), "changed manual");
            if (pass == 0) {
                require(saved, "missing receipt");
                confirmed = Files.readAllBytes(point);
                EngineResumeGeneration.validate(Arrays.copyOf(confirmed, EngineResumeGeneration.SIZE));
            } else {
                require(Arrays.equals(confirmed, Files.readAllBytes(point)), "auto consumed");
                if (pass == 1) first = f.panels.clone();
                else require(Arrays.equals(first, f.panels) == (pass == 2), "wrong destination");
            }
        }
        System.out.println("PASS JNI automatic point, receipt, two cold resumes and independent manual");
    }

    public static void main(String[] args) throws Exception {
        System.loadLibrary("sky_player");
        Path scratch = Path.of(args[0]).toRealPath();
        require(scratch.getParent().equals(Path.of(System.getProperty("java.io.tmpdir")).toRealPath())
                && scratch.getFileName().toString().matches("run-[0-9a-f]{32}"), "scratch root");
        Path root = Files.createDirectory(scratch.resolve("app"));
        require(CartridgeImport.install(root.toFile(), Files.newInputStream(Path.of(args[1])),
                new CartridgeImport.Cancellation(), null) == CartridgeImport.Result.IMPORTED,
                "cartridge import");
        try {
            fresh(root, Path.of(args[2]), Path.of(args[3]));
            existing(root, Path.of(args[2]), Path.of(args[4]));
            String route = System.getProperty("sky.selection.auto");
            if (route != null) automatic(root, Path.of(route));
            System.out.println("PASS selector, native menu, 11 image pairs, duplicate and resume");
        } finally { PlayerActivity.close(handle); }
    }
}
