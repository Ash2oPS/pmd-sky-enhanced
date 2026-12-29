// Offline synthetic checks for the Java 17 packer. No supplied files are used.
import java.awt.image.BufferedImage;
import java.io.ByteArrayOutputStream;
import java.io.DataOutputStream;
import java.io.IOException;
import java.io.PrintStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.Comparator;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.FutureTask;
import java.util.zip.CRC32;
import java.util.zip.DeflaterOutputStream;
import javax.imageio.ImageIO;
import javax.imageio.ImageWriteParam;
import javax.imageio.ImageWriter;
import javax.imageio.IIOImage;
import javax.imageio.stream.MemoryCacheImageOutputStream;

public final class PackFacesCheck {
    private static final String[] NAMES = ("Normal Happy Pain Angry Worried Sad Crying Shouting "
            + "Teary-Eyed Determined Joyous Inspired Surprised Dizzy Special0 Special1 Sigh Stunned "
            + "Special2 Special3").split(" ");
    private static final String ROOT_ROW = "39\t0\t1\t0039\n";
    private static final String CREDIT = "line A\r\nCrédit témoin β\t2019\n";
    private final Path scratch;
    private final Path source;
    private final Path catalog;
    private final Path output;
    private final Path notes;
    private int refusals;
    private int links;

    private PackFacesCheck(Path scratch) throws IOException {
        this.scratch = scratch;
        source = Files.createDirectories(scratch.resolve("private-source"));
        catalog = scratch.resolve("private-table.tsv");
        output = scratch.resolve("faces.sky");
        notes = scratch.resolve("faces.sky.credits.txt");
    }

    private static void check(boolean ok, String step) {
        if (!ok) throw new AssertionError(step);
    }

    private record Result(int status, String text) {}

    private static Result run(String... args) {
        ByteArrayOutputStream log = new ByteArrayOutputStream();
        try (PrintStream stream = new PrintStream(log, true, StandardCharsets.UTF_8)) {
            int status = PackFaces.run(args, stream, stream);
            String text = log.toString(StandardCharsets.UTF_8);
            check(!text.contains("private-") && !text.contains("Crédit"), "unsafe diagnostic");
            return new Result(status, text);
        }
    }

    private Result pack() {
        return run(source.toString(), catalog.toString(), output.toString(), "--modified");
    }

    private void clean() throws IOException {
        Files.deleteIfExists(output);
        Files.deleteIfExists(notes);
        try (var files = Files.list(scratch)) {
            check(files.noneMatch(p -> p.toString().endsWith(".part")), "leaked temporary file");
        }
    }

    private void reject(Result result) throws IOException {
        check(result.status != 0 && !result.text.isEmpty(), "expected refusal");
        check(Files.notExists(output) && Files.notExists(notes), "partial publication");
        clean();
        refusals++;
    }

    private Path folder(String relative) throws IOException {
        Path p = Files.createDirectories(source.resolve("portrait").resolve(relative));
        Files.writeString(p.resolve("credits.txt"), CREDIT + relative);
        return p;
    }

    private static int color(int seed, int x, int y) {
        return (x + 3 * y) % 29 == 0 ? 0x00112233 : 0xff000000 | seed << 16 | y << 8 | x;
    }

    private static byte[] image(int seed, boolean interlaced) throws IOException {
        BufferedImage image = new BufferedImage(40, 40, BufferedImage.TYPE_INT_ARGB);
        for (int y = 0; y < 40; y++) {
            for (int x = 0; x < 40; x++) image.setRGB(x, y, color(seed, x, y));
        }
        return png(image, interlaced);
    }

    private static byte[] png(BufferedImage image, boolean interlaced) throws IOException {
        ByteArrayOutputStream data = new ByteArrayOutputStream();
        ImageWriter writer = ImageIO.getImageWritersByFormatName("png").next();
        try (MemoryCacheImageOutputStream out = new MemoryCacheImageOutputStream(data)) {
            writer.setOutput(out);
            ImageWriteParam params = writer.getDefaultWriteParam();
            params.setProgressiveMode(interlaced ? ImageWriteParam.MODE_DEFAULT : ImageWriteParam.MODE_DISABLED);
            writer.write(null, new IIOImage(image, null, null), params);
        } finally {
            writer.dispose();
        }
        return data.toByteArray();
    }

    private static void chunk(DataOutputStream out, String tag, byte[] payload) throws IOException {
        CRC32 crc = new CRC32();
        crc.update(tag.getBytes(StandardCharsets.US_ASCII));
        crc.update(payload);
        out.writeInt(payload.length);
        out.writeBytes(tag);
        out.write(payload);
        out.writeInt((int) crc.getValue());
    }

    // CRC-correct files with invalid decoded data, independent of ImageIO.
    private static byte[] malformed(int width, int length, int filter, String extra) throws IOException {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (DataOutputStream out = new DataOutputStream(bytes)) {
            out.writeLong(0x89504e470d0a1a0aL);
            chunk(out, "IHDR", ByteBuffer.allocate(13).putInt(width).putInt(40)
                    .put((byte) 8).put((byte) 6).array());
            if (extra != null) chunk(out, extra, new byte[8]);
            ByteArrayOutputStream z = new ByteArrayOutputStream();
            try (DeflaterOutputStream stream = new DeflaterOutputStream(z)) {
                byte[] raw = new byte[length];
                raw[0] = (byte) filter;
                raw[4] = -1;
                stream.write(raw);
            }
            chunk(out, "IDAT", z.toByteArray());
            chunk(out, "IEND", new byte[0]);
        }
        return bytes.toByteArray();
    }

    private static void record(ByteBuffer data, int national, int primary, int emotion,
            int rank, int seed) {
        check(data.getShort() == national && data.getShort() == primary && data.get() == emotion
                && data.get() == rank && data.getShort() == 0, "record order or rank");
        for (int y = 0; y < 40; y++) {
            for (int x = 0; x < 40; x++) {
                int expected = color(seed, x, y);
                check(data.getInt() == (expected >>> 24 == 0 ? 0 : expected), "pixel or alpha");
            }
        }
    }

    private void positive() throws IOException {
        Path base = folder("0039");
        Path first = folder("0039/0003");
        Path second = folder("0039/0001");
        Path alt = folder("0039/0002");
        Path form = folder("0039/0000/0017");
        Path last = folder("0492/0009");
        Files.write(base.resolve("Special0.png"), image(8, false));
        Files.write(base.resolve("Sad.png"), image(7, false));
        Files.write(alt.resolve("Sad.png"), image(6, false));
        Files.write(alt.resolve("Normal^.png"), image(5, false));
        Files.write(first.resolve("Normal.png"), image(1, false));
        Files.write(second.resolve("Normal.png"), image(2, false));
        Files.write(second.resolve("Happy.png"), image(3, false));
        Files.write(form.resolve("Happy.png"), image(4, true));
        for (int i = 0; i < 40; i++) {
            String name = NAMES[i % 20] + (i >= 20 ? "^" : "") + ".png";
            Files.write(last.resolve(name), image(100 + i, i % 2 == 0));
        }
        Files.writeString(catalog, "\ufeff492\t599\t1\t0492/0009\r\n" + ROOT_ROW
                + "39\t17\t2\t0039/0000/0017\n39\t0\t2\t0039/0002\n"
                + "39\t0\t3\t0039/0003\n39\t0\t3\t0039/0001\n39\t0\t3\t0039/0008\n");
        Result result = pack();
        check(result.status == 0 && result.text.contains("ties_first_row=1"), "pack or tie");
        byte[] all = Files.readAllBytes(output);
        ByteBuffer data = ByteBuffer.wrap(all).order(ByteOrder.LITTLE_ENDIAN);
        check(data.getLong() == 0x3145434146594b53L && data.getInt() == 46, "magic or count");
        record(data, 39, 0, 0, 3, 1);
        record(data, 39, 0, 1, 3, 3);
        record(data, 39, 0, 5, 2, 6);
        record(data, 39, 0, 14, 1, 8);
        record(data, 39, 0, 20, 2, 5);
        record(data, 39, 17, 1, 2, 4);
        for (int i = 0; i < 40; i++) record(data, 492, 599, i, 1, 100 + i);
        check(!data.hasRemaining(), "trailing bytes");
        String report = Files.readString(notes);
        check(report.contains("PMDCollab") && report.contains("CC BY-NC 4.0")
                && report.contains("modifications") && report.contains("Tie for Normal.png")
                && !report.contains("private-"), "source notices");
        for (String id : new String[] {"0039", "0039/0001", "0039/0002", "0039/0003",
                "0039/0000/0017", "0492/0009"}) {
            check(report.contains(CREDIT + id), "raw credits");
        }
        check(pack().status != 0 && Arrays.equals(Files.readAllBytes(output), all)
                && Files.readString(notes).equals(report), "overwrote complete pack");
        clean();
        check(pack().status == 0 && Arrays.equals(Files.readAllBytes(output), all)
                && Files.readString(notes).equals(report), "not deterministic");
        clean();
    }

    private void extended() throws IOException {
        Files.write(folder("0493").resolve("Normal.png"), image(21, false));
        Files.write(folder("1025").resolve("Normal.png"), image(22, false));
        Files.write(folder("1025/0001").resolve("Normal.png"), image(23, false));
        Files.write(folder("1025/0002").resolve("Normal.png"), image(24, false));
        String catalogRows = "1025\t551\t1\t1025/0001\n493\t537\t1\t0493\n"
                + "1025\t550\t1\t1025\n1025\t550\t3\t1025/0002\n";
        Files.writeString(catalog, catalogRows);
        check(pack().status == 0, "extended portraits");
        var data = ByteBuffer.wrap(Files.readAllBytes(output)).order(ByteOrder.LITTLE_ENDIAN);
        check(data.position(8).getInt() == 3, "extended count");
        record(data, 493, 537, 0, 1, 21);
        record(data, 1025, 550, 0, 3, 24);
        record(data, 1025, 551, 0, 1, 23);
        check(!data.hasRemaining(), "extended trailing bytes");
        clean();
        // Keep valid artwork present so a missing directory cannot explain a refusal.
        for (String invalid : new String[] {
                "493\t0\t1\t0493", "493\t536\t1\t0493", "1025\t552\t1\t1025",
                "1026\t538\t1\t1026", "1025\t538\t1\t1024", "0493\t538\t1\t0493",
                "1025\t537\t1\t1025", "39\t551\t1\t0039"}) {
            Files.writeString(catalog, catalogRows + invalid);
            reject(pack());
        }
    }

    private static byte[] twoTone(int color) throws IOException {
        int samples = color == 2 ? 3 : color == 4 ? 2 : 1;
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (DataOutputStream out = new DataOutputStream(bytes)) {
            out.writeLong(0x89504e470d0a1a0aL);
            chunk(out, "IHDR", ByteBuffer.allocate(13).putInt(40).putInt(40)
                    .put((byte) 8).put((byte) color).array());
            if (color == 3) {
                chunk(out, "PLTE", new byte[]{22, 23, 24, 11, 12, 13});
                chunk(out, "tRNS", new byte[]{0});
            } else if (color != 4) {
                chunk(out, "tRNS", new byte[2 * samples]);
            }
            ByteArrayOutputStream z = new ByteArrayOutputStream();
            try (DeflaterOutputStream stream = new DeflaterOutputStream(z)) {
                byte[] raw = new byte[40 * (1 + samples * 40)];
                raw[1] = color == 3 ? (byte) 1 : (byte) 11;
                if (color == 2) {
                    raw[2] = 12;
                    raw[3] = 13;
                }
                if (color == 4) raw[2] = -1;
                stream.write(raw);
            }
            chunk(out, "IDAT", z.toByteArray());
            chunk(out, "IEND", new byte[0]);
        }
        return bytes.toByteArray();
    }

    private void formats() throws IOException {
        Files.writeString(catalog, ROOT_ROW);
        Path normal = source.resolve("portrait/0039/Normal.png");
        for (int type : new int[]{0, 2, 3, 4}) {
            Files.write(normal, twoTone(type));
            check(pack().status == 0, "valid PNG type " + type);
            ByteBuffer data = ByteBuffer.wrap(Files.readAllBytes(output)).order(ByteOrder.LITTLE_ENDIAN);
            int expected = type == 2 || type == 3 ? 0xff0b0c0d : 0xff0b0b0b;
            check(data.getInt(20) == expected && data.getInt(24) == 0, "samples for PNG type " + type);
            clean();
        }
        Files.delete(normal);
    }

    private void negative() throws IOException {
        for (String line : new String[] {
                "", "039\t0\t1\t0039", "39\t0\t4\t0039", "39\t600\t1\t0039",
                "493\t0\t1\t0493", "39\t0\t1\t0040", "39\t0\t1\t0039/../0000",
                "39\t0\t1\t0039\\0000", "39\t0\t1\t0039/", "39\t0\t1\t/0039",
                "39\t0\t1\t0039\t7", "39\t0\t1\t0039/0008", ROOT_ROW.repeat(20_001)}) {
            Files.writeString(catalog, line);
            reject(pack());
        }
        Files.write(catalog, new byte[]{(byte) 0xf0});
        reject(pack());
        Files.writeString(catalog, ROOT_ROW);
        reject(run(source.resolve("../private-source").toString(), catalog.toString(), output.toString()));
        reject(run(source.toString(), catalog.toString(), output.toString(), "--bad"));
        Path base = source.resolve("portrait/0039");
        Path raw = base.resolve("credits.txt");
        Files.delete(raw);
        reject(pack());
        for (byte[] b : new byte[][]{{}, {0}, {' '}, {(byte) 0xf0}, new byte[262145]}) {
            Files.write(raw, b);
            reject(pack());
        }
        Files.writeString(raw, CREDIT);
        Path normal = base.resolve("Normal.png");
        byte[] valid = image(255, false);
        byte[] corrupt = valid.clone();
        corrupt[40] ^= 1;
        BufferedImage partiallyClear = new BufferedImage(40, 40, BufferedImage.TYPE_INT_ARGB);
        byte[] invisible = png(partiallyClear, false);
        partiallyClear.setRGB(1, 2, 0x7f0080ff);
        for (byte[] bad : new byte[][] {
                {}, {1,2,3}, Arrays.copyOf(valid, 44), Arrays.copyOf(valid, valid.length + 1),
                corrupt, invisible, png(partiallyClear, false), new byte[65537],
                malformed(65535, 6440, 0, null), malformed(40, 6439, 0, null),
                malformed(40, 1 << 20, 0, null), malformed(40, 6440, 5, null),
                malformed(40, 6440, 0, "acTL"), malformed(40, 6440, 0, "BADX")}) {
            Files.write(normal, bad);
            reject(pack());
        }
        Files.delete(normal);
        Path typo = base.resolve("Misspelled.png");
        Files.write(typo, valid);
        reject(pack());
        Files.delete(typo);
        Files.writeString(notes, "keep");
        check(pack().status != 0 && Files.notExists(output) && Files.readString(notes).equals("keep"),
                "replaced credits");
        Files.delete(notes);
        Files.writeString(output, "keep");
        check(pack().status != 0 && Files.notExists(notes) && Files.readString(output).equals("keep"),
                "replaced data");
        Files.delete(output);
    }

    private void links() throws IOException {
        Path link = scratch.resolve("alias");
        try {
            Files.createSymbolicLink(link, source.toAbsolutePath());
        } catch (IOException | UnsupportedOperationException e) {
            return; // Windows hosts may withhold symbolic link privileges.
        }
        try {
            reject(run(link.toString(), catalog.toString(), output.toString()));
            links++;
        } finally {
            Files.delete(link);
        }
        Path alias = source.resolve("portrait/0039/Angry.png");
        Files.createSymbolicLink(alias, alias.resolveSibling("Sad.png").toAbsolutePath());
        try {
            reject(pack());
            links++;
        } finally {
            Files.delete(alias);
        }
    }

    private void race() throws Exception {
        Path base = source.resolve("portrait/0039");
        Files.write(base.resolve("Normal.png"), png(new BufferedImage(40, 40,
                BufferedImage.TYPE_BYTE_INDEXED), false));
        CountDownLatch start = new CountDownLatch(1);
        FutureTask<Result> a = new FutureTask<>(() -> { start.await(); return pack(); });
        FutureTask<Result> b = new FutureTask<>(() -> { start.await(); return pack(); });
        new Thread(a).start();
        new Thread(b).start();
        start.countDown();
        check((a.get().status == 0) ^ (b.get().status == 0), "concurrent publication");
        check(Files.size(output) == 12 + 3 * 6408 && Files.readString(notes).contains(CREDIT),
                "incomplete racing pair");
        clean();
    }

    private void limit() throws IOException {
        // Reuse forty synthetic inputs for five hundred independent form keys.
        StringBuilder rows = new StringBuilder();
        for (int i = 0; i < 500; i++) rows.append("492\t").append(i).append("\t1\t0492/0009\n");
        Files.writeString(catalog, rows);
        check(pack().status == 0 && Files.size(output) == 128_160_012, "record limit");
        clean();
        Files.writeString(catalog, rows.append("492\t500\t1\t0492/0009\n"));
        reject(pack());
    }

    public static void main(String[] args) throws Exception {
        Path parent = Path.of("target/evidence/pack-audit").toAbsolutePath().normalize();
        Files.createDirectories(parent);
        Path work = Files.createTempDirectory(parent, "synthetic-");
        try {
            PackFacesCheck suite = new PackFacesCheck(work);
            suite.positive();
            suite.extended();
            suite.formats();
            suite.negative();
            suite.links();
            suite.race();
            boolean stress = Arrays.equals(args, new String[]{"--limit"});
            if (stress) suite.limit();
            System.out.printf("PASS records=46 extended=3 refusals=%d symlink_checks=%d concurrent_winners=1 limit=%b%n",
                    suite.refusals, suite.links, stress);
        } finally {
            check(work.getParent().equals(parent) && !Files.isSymbolicLink(work), "scratch root");
            try (var files = Files.walk(work)) {
                for (Path file : files.sorted(Comparator.reverseOrder()).toList()) Files.delete(file);
            }
        }
    }
}
