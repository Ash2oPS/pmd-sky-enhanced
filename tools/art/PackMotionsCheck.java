// Geometric test patterns only. The test never opens a supplied catalog or sprite.
import java.awt.image.BufferedImage;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.PrintStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.Comparator;
import javax.imageio.IIOImage;
import javax.imageio.ImageIO;
import javax.imageio.ImageWriteParam;
import javax.imageio.stream.MemoryCacheImageOutputStream;

public final class PackMotionsCheck {
    private static final String CREDIT = "line A\r\nCrédit témoin β\t2019\n";
    private static final String ONE = "39\t39\t1\t0039\n";
    private static final String ALL = "201\t202\t1\t0201/0002\n" + ONE
            + "39\t39\t2\t0039/0001\n39\t39\t3\t0039/0002\n39\t39\t3\t0039/0003\n"
            + "201\t201\t1\t0201\n39\t39\t1\t0039/0020\n";
    private final Path scratch;
    private final Path source;
    private final Path catalog;
    private final Path output;
    private final Path notes;
    private int refusals;

    private PackMotionsCheck(Path work) throws IOException {
        scratch = work;
        source = Files.createDirectories(work.resolve("private-source"));
        catalog = work.resolve("private-table.tsv");
        output = work.resolve("motions.sky");
        notes = work.resolve("motions.sky.credits.txt");
    }

    private static void check(boolean ok, String step) {
        if (!ok) throw new AssertionError(step);
    }

    private record Result(int status, String text) {}

    private Result pack() {
        String[] args = {source.toString(), catalog.toString(), output.toString(), "--modified"};
        var log = new ByteArrayOutputStream();
        try (var stream = new PrintStream(log, true, StandardCharsets.UTF_8)) {
            int status = PackMotions.run(args, stream, stream);
            String text = log.toString(StandardCharsets.UTF_8);
            check(!text.contains("private-") && !text.contains("Crédit"), "unsafe diagnostic");
            return new Result(status, text);
        }
    }

    private void clean() throws IOException {
        Files.deleteIfExists(output);
        Files.deleteIfExists(notes);
        try (var files = Files.list(scratch)) {
            check(files.noneMatch(p -> p.toString().endsWith(".part")), "leaked temporary");
        }
    }

    private Result reject(String reason) throws IOException {
        Result r = pack();
        check(r.status == 1 && r.text.contains("Import refused."), reason);
        check(Files.notExists(output) && Files.notExists(notes), "partial output");
        clean();
        refusals++;
        return r;
    }

    private Path folder(String relative) throws IOException {
        Path p = Files.createDirectories(source.resolve("sprite").resolve(relative));
        Files.writeString(p.resolve("credits.txt"), CREDIT + relative + "\n");
        return p;
    }

    private static String doc(String body) {
        return "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<AnimData><ShadowSize>1</ShadowSize>"
                + "<Anims>" + body + "</Anims></AnimData>";
    }

    private static String anim(String name, int index, int n) {
        StringBuilder xml = new StringBuilder("<Anim><Name>" + name + "</Name>");
        if (index >= 0) xml.append("<Index>").append(index).append("</Index>");
        xml.append("<FrameWidth>10</FrameWidth><FrameHeight>8</FrameHeight>");
        if (n > 1) xml.append("<RushFrame>0</RushFrame><HitFrame>1</HitFrame><ReturnFrame>1</ReturnFrame>");
        xml.append("<Durations>");
        for (int i = 0; i < n; i++) xml.append("<Duration>").append(2 * i + 1).append("</Duration>");
        return xml.append("</Durations></Anim>").toString();
    }

    private static String alias(String name, int index, String target) {
        return "<Anim><Name>" + name + "</Name><Index>" + index + "</Index><CopyOf>"
                + target + "</CopyOf></Anim>";
    }

    private static void png(Path file, BufferedImage image) throws IOException {
        var writer = ImageIO.getImageWritersByFormatName("png").next();
        try (var target = Files.newOutputStream(file);
                var out = new MemoryCacheImageOutputStream(target)) {
            writer.setOutput(out);
            var params = writer.getDefaultWriteParam();
            params.setProgressiveMode(ImageWriteParam.MODE_DEFAULT);
            writer.write(null, new IIOImage(image, null, null), params);
        } finally {
            writer.dispose();
        }
    }

    private static void sheets(Path folder, String name, int bars, int directions, int seed)
            throws IOException {
        BufferedImage[] sheets = new BufferedImage[3];
        for (int k = 0; k < sheets.length; k++) {
            sheets[k] = new BufferedImage(10 * bars, 8 * directions, BufferedImage.TYPE_INT_ARGB);
        }
        for (int d = 0; d < directions; d++) {
            for (int i = 0; i < bars; i++) {
                int x = 10 * i, y = 8 * d;
                int left = x + 2 + i % 2, top = y + 3;
                int value = 0xff000000 | seed << 16 | d << 8 | i;
                sheets[0].setRGB(left, top, value);
                sheets[0].setRGB(left + 1, top, 0x00123456);
                sheets[0].setRGB(left + 2, top + 1, 0xff098765);
                sheets[1].setRGB(left, top, 0xffffff00);
                sheets[1].setRGB(left + 1, top, 0xff0000ff);
                if (i != 0) sheets[1].setRGB(x, y, 0xff000000);
                sheets[2].setRGB(x + d, y + 2 * i, 0xffffffff);
                sheets[2].setRGB(x + 9, y + 7, 0xff00ff00);
            }
        }
        png(folder.resolve(name + "-Anim.png"), sheets[0]);
        png(folder.resolve(name + "-Offsets.png"), sheets[1]);
        png(folder.resolve(name + "-Shadow.png"), sheets[2]);
    }

    private void fixture() throws IOException {
        Files.writeString(catalog, ALL);
        Path base = folder("0039");
        Files.writeString(base.resolve("AnimData.xml"), doc(anim("Walk", 0, 2)
                + anim("Attack", 1, 3) + alias("Twirl", 4, "Rotate") + anim("Rotate", 12, 3)
                + anim("Hurt", 6, 1) + anim("Idle", 7, 2) + anim("Unused", -1, 1)));
        sheets(base, "Walk", 2, 8, 1);
        sheets(base, "Attack", 3, 8, 2);
        sheets(base, "Rotate", 3, 8, 3);
        sheets(base, "Hurt", 1, 8, 4);
        sheets(base, "Idle", 2, 1, 5);
        Path alt = folder("0039/0001");
        Files.writeString(alt.resolve("AnimData.xml"), doc(anim("Walk", 0, 2)
                + anim("Attack", 1, 3) + anim("Hurt", 6, 1)));
        sheets(alt, "Walk", 2, 8, 6);
        sheets(alt, "Attack", 3, 8, 7);
        int color = 8;
        for (String id : new String[] {"0039/0002", "0039/0003", "0201", "0201/0002"}) {
            Path p = folder(id);
            Files.writeString(p.resolve("AnimData.xml"), doc(anim("Walk", 0, 2)));
            sheets(p, "Walk", 2, 8, color++);
        }
    }

    private static void verify(ByteBuffer data, int national, int primary, int index, int rank,
            int directions, int frames, int seed) {
        check(data.getShort() == national && data.getShort() == primary, "species or form");
        check(data.get() == index && data.get() == rank, "index or rank");
        check(data.get() == directions && data.get() == frames, "sheet shape");
        for (int f = 1; f <= frames; f++) check(data.getShort() == f * f, "cumulative duration");
        for (int d = 0; d < directions; d++) {
            for (int f = 0; f < frames; f++) {
                check(data.get() == 3 && data.get() == 2, "tight bounds");
                check(data.get() == d - 2 - f % 2 && data.get() == 2 * f - 3, "signed anchor");
                check(data.getInt() == (0xff000000 | seed << 16 | d << 8 | f), "order or color");
                for (int i = 0; i < 4; i++) check(data.getInt() == 0, "transparent pixel");
                check(data.getInt() == 0xff098765, "last pixel");
            }
        }
    }

    private void positive() throws IOException {
        fixture();
        Result result = pack();
        check(result.status == 0 && result.text.contains("motions=7 poses=106")
                && result.text.contains("classic=5 altcolor=1 alternate=1 ties_first_row=1")
                && result.text.contains("missing_sets=1 excluded_indices=2"), result.text);
        byte[] raw = Files.readAllBytes(output);
        var data = ByteBuffer.wrap(raw).order(ByteOrder.LITTLE_ENDIAN);
        check(new String(raw, 0, 8, StandardCharsets.US_ASCII).equals("SKYMOTN1")
                && data.position(8).getInt() == 7, "header");
        verify(data, 39, 39, 0, 3, 8, 2, 8);
        verify(data, 39, 39, 1, 2, 8, 3, 7);
        verify(data, 39, 39, 4, 1, 8, 3, 3);
        verify(data, 39, 39, 6, 1, 8, 1, 4);
        verify(data, 39, 39, 7, 1, 1, 2, 5);
        verify(data, 201, 201, 0, 1, 8, 2, 10);
        verify(data, 201, 202, 0, 1, 8, 2, 11);
        check(!data.hasRemaining(), "trailing bytes");
        String report = Files.readString(notes);
        check(report.contains("CC BY-NC 4.0") && report.contains("modifications")
                && report.contains("Rotate-Anim.png") && report.contains("Tie for index 0")
                && !report.contains(CREDIT + "0039/0003"), "provenance");
        for (String id : new String[] {"0039", "0039/0001", "0039/0002", "0201", "0201/0002"}) {
            check(report.contains(CREDIT + id + "\n"), "raw credits");
        }
        check(pack().status == 1 && Arrays.equals(raw, Files.readAllBytes(output))
                && report.equals(Files.readString(notes)), "overwrite");
        clean();
        check(pack().status == 0 && Arrays.equals(raw, Files.readAllBytes(output))
                && report.equals(Files.readString(notes)), "repeatability");
    }

    private void negative() throws IOException {
        clean();
        Files.writeString(catalog, ONE);
        Path folder = folder("0039");
        Path xml = folder.resolve("AnimData.xml");
        String walk = anim("Walk", 0, 2);
        String good = doc(walk);
        String dtd = "<!DOCTYPE AnimData [<!ENTITY x SYSTEM 'urn:private-forbidden'>]>";
        for (String invalid : new String[] {
                good.replace("<AnimData>", dtd + "<AnimData>").replace("Walk", "&x;"),
                good.replace("<AnimData>", "<!DOCTYPE AnimData><AnimData>"),
                good.replace("<AnimData>", "<AnimData unexpected='true'>"),
                good.replace("<Anims>", "<extra/><Anims>"),
                good.replace("UTF-8", "ISO-8859-1"),
                good.replace("Walk", "../Walk"),
                good.replace("Walk", "private-name"),
                good.replace("Walk", "<nested>value</nested>"),
                good.replace("Walk", "<a>".repeat(10) + "</a>".repeat(10)),
                good.replace("Walk", "<" + "a".repeat(90) + "/>"),
                good.replace("10</FrameWidth>", "9</FrameWidth>"),
                good.replace("10</FrameWidth>", "130</FrameWidth>"),
                good.replace("<Index>0", "<Index>44"),
                good.replace("<Index>0", "<Index>0</Index><Index>0"),
                good.replace("<Duration>1", "<Duration>0"),
                good.replace("<Duration>1", "<Duration>65535"),
                good.replace("<HitFrame>1", "<HitFrame>2"),
                good.replace("<Duration>1", "<Duration>-1"),
                good.replace("</AnimData>", ""), good + "after", good + " ".repeat(262144),
                doc(walk + anim("Walk", 1, 2)), doc(walk + anim("walk", 1, 2)),
                doc(walk + anim("Other", 0, 2)), doc(anim("Walk", 0, 65)),
                doc(alias("Walk", 0, "Absent")), doc(alias("Walk", 0, "Walk")),
                doc(alias("Walk", 0, "Back") + alias("Back", 1, "Walk")),
                doc(alias("Walk", 0, "Rotate") + anim("Rotate", 12, 3)),
                doc(walk + alias("Other", 1, "Walk") + alias("Third", 4, "Other")),
                doc(walk + alias("Other", 1, "Walk").replace("<CopyOf>", "<FrameWidth>10</FrameWidth><CopyOf>")),
                doc(anim("Walk", -1, 2)), doc(anim("Walk", 3, 2)), doc(anim("Missing", 0, 1))
        }) {
            Files.writeString(xml, invalid);
            reject("XML refusal " + refusals);
        }
        Files.write(xml, new byte[] {(byte) 0xc3, 0x28});
        reject("invalid UTF-8");
        Files.delete(xml);
        reject("missing metadata");
        Files.writeString(xml, good);
        for (String suffix : new String[] {"Anim", "Offsets", "Shadow"}) {
            Path file = folder.resolve("Walk-" + suffix + ".png");
            byte[] original = Files.readAllBytes(file);
            Files.delete(file);
            reject("partial triplet");
            Files.write(file, Arrays.copyOf(original, original.length - 1));
            reject("truncated PNG");
            png(file, new BufferedImage(20, 16, BufferedImage.TYPE_INT_ARGB));
            reject("two directions");
            png(file, new BufferedImage(20, 64, BufferedImage.TYPE_INT_ARGB));
            reject("empty frame or absent marker");
            BufferedImage image = ImageIO.read(new java.io.ByteArrayInputStream(original));
            image.setRGB(19, 62, 0xffffffff);
            if (!suffix.equals("Anim")) {
                png(file, image);
                reject("duplicate marker");
            }
            image.setRGB(19, 62, 0x807f7f7f);
            png(file, image);
            reject("partial alpha");
            Files.write(file, original);
        }
        // A corrupt losing candidate must not be hidden by a valid higher rank.
        Files.writeString(catalog, ALL);
        Files.write(folder.resolve("Walk-Shadow.png"), new byte[] {1});
        reject("malformed lower priority");
        fixture();
        Files.delete(folder.resolve("credits.txt"));
        reject("missing selected credits");
        Files.writeString(catalog, ONE.replace("0039", "0039/../0039"));
        reject("traversal");
    }

    private void bounds() throws IOException {
        Files.writeString(catalog, ONE);
        Path folder = folder("0039");
        Path xml = folder.resolve("AnimData.xml");
        Path colors = folder.resolve("Walk-Anim.png");
        Path body = folder.resolve("Walk-Offsets.png");
        Path shadow = folder.resolve("Walk-Shadow.png");
        Files.writeString(xml, doc(anim("Walk", 0, 1))
                .replace("10</FrameWidth>", "128</FrameWidth>")
                .replace("8</FrameHeight>", "128</FrameHeight>"));
        BufferedImage square = new BufferedImage(128, 128, BufferedImage.TYPE_INT_ARGB);
        square.setRGB(127, 0, 0xff012345);
        png(colors, square);
        square.setRGB(127, 0, 0xff00ff00);
        png(body, square);
        square.setRGB(127, 0, 0);
        square.setRGB(0, 127, 0xffffffff);
        png(shadow, square);
        check(pack().status == 0, "extreme anchor");
        var image = ByteBuffer.wrap(Files.readAllBytes(output)).order(ByteOrder.LITTLE_ENDIAN);
        image.position(22);
        check(image.get() == 1 && image.get() == 1 && image.get() == -127 && image.get() == 127
                && image.getInt() == 0xff012345 && !image.hasRemaining(), "anchor bounds");
        clean();
        square.setRGB(0, 127, 0xff0000ff);
        png(body, square);
        reject("missing body center");
        square.setRGB(0, 127, 0xff01ff00);
        png(body, square);
        reject("ambiguous channel");

        String wide = doc(anim("Walk", 0, 64)).replace("10</FrameWidth>", "64</FrameWidth>")
                .replace("8</FrameHeight>", "2</FrameHeight>")
                .replace("<Duration>1</Duration>", "<Duration>61440</Duration>");
        Files.writeString(xml, wide);
        BufferedImage line = new BufferedImage(4096, 2, BufferedImage.TYPE_INT_ARGB);
        for (int i = 0; i < 64; i++) line.setRGB(i * 64, 0, 0xffffffff);
        png(colors, line);
        png(body, line);
        png(shadow, line);
        check(pack().status == 0, "maximum width and duration");
        var data = ByteBuffer.wrap(Files.readAllBytes(output)).order(ByteOrder.LITTLE_ENDIAN);
        check(data.get(19) == 64 && Short.toUnsignedInt(data.getShort(20)) == 61440
                && Short.toUnsignedInt(data.getShort(146)) == 65535
                && data.limit() == 148 + 8 * 64, "unsigned duration bounds");
        clean();
        Files.writeString(xml, wide.replace("64</FrameWidth>", "66</FrameWidth>"));
        check(reject("overwide sheet").text.contains("Unsupported frame"), "width guard");
    }

    private void limit() throws IOException {
        Path folder = folder("0039");
        String xml = doc(anim("Walk", 0, 8)).replace("10</FrameWidth>", "128</FrameWidth>")
                .replace("8</FrameHeight>", "128</FrameHeight>");
        Files.writeString(folder.resolve("AnimData.xml"), xml);
        BufferedImage image = new BufferedImage(1024, 1024, BufferedImage.TYPE_INT_ARGB);
        BufferedImage dots = new BufferedImage(1024, 1024, BufferedImage.TYPE_INT_ARGB);
        for (int y = 0; y < 1024; y++) {
            for (int x = 0; x < 1024; x++) {
                image.setRGB(x, y, 0xff012345);
                if (x % 128 == 0 && y % 128 == 0) dots.setRGB(x, y, 0xffffffff);
            }
        }
        png(folder.resolve("Walk-Anim.png"), image);
        png(folder.resolve("Walk-Offsets.png"), dots);
        png(folder.resolve("Walk-Shadow.png"), dots);
        StringBuilder rows = new StringBuilder();
        for (int i = 1; i <= 31; i++) rows.append("39\t").append(i).append("\t1\t0039\n");
        Files.writeString(catalog, rows);
        check(pack().status == 0 && Files.size(output) == 12L + 31L * (24 + 64 * 65540),
                "31 maximum-area sheets");
        clean();
        Files.writeString(catalog, rows.append("39\t32\t1\t0039\n"));
        check(reject("maximum pack size").text.contains("exceeds 128 MiB"), "specific cap");
    }

    public static void main(String[] args) throws Exception {
        boolean fixture = Arrays.equals(args, new String[] {"--fixture"});
        boolean stress = Arrays.equals(args, new String[] {"--limit"});
        check(args.length == 0 || stress || fixture, "expected --fixture or --limit");
        Path parent = Path.of("target/evidence/pack-audit").toAbsolutePath().normalize();
        Files.createDirectories(parent);
        Path work = Files.createTempDirectory(parent, "motion-");
        boolean keep = false;
        try {
            var suite = new PackMotionsCheck(work);
            suite.positive();
            if (fixture) {
                keep = true;
                System.out.println("PASS fixture=" + work.getFileName());
                return;
            }
            suite.negative();
            suite.bounds();
            if (stress) suite.limit();
            System.out.printf("PASS motions=7 poses=106 boundary_poses=65 refusals=%d limit=%b%n",
                    suite.refusals, stress);
        } finally {
            if (!keep) {
                check(work.getParent().equals(parent) && !Files.isSymbolicLink(work), "scratch root");
                try (var files = Files.walk(work)) {
                    for (Path file : files.sorted(Comparator.reverseOrder()).toList()) Files.delete(file);
                }
            }
        }
    }
}
