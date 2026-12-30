// Isolated Java 17 integration checks. All names, IDs and geometry are synthetic.
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.Comparator;
import java.util.List;

public final class PackCreditsCheck {
    private static final String DIRECTORY = "\ufeffName\tDiscord\tContact\r\n"
            + "Alice\t<@!1001>\tprivate-contact@example.invalid\r\n"
            + "Bob\tBRIGHT\thttps://example.invalid/private-contact\r\n"
            + "Éclat\t<@1003>\t<@123456789012345678>\r\n"
            + "月\tMOON\t\r\nMia\tSHEET\t\r\n"
            + "Unselected\tDROP\t\r\nArchived\t<@!4004>\t\r\n"
            + "\t<@5005>\tprivate-contact\r\nUnused\t<@!6006>\t";
    private static final String TIMESTAMP = "2021-08-10 21:11:03.642229\t";
    private static final String START = "\nArtist index v1\n";
    private static final String END = "End artist index\n";
    private static final String PORTRAIT = "\ufeff" + current("<@1001>", "Happy")
            + current("DROP", "Normal,Angry") + current("<@!5005>", "Happy")
            + TIMESTAMP + "<@!4004>\tOLD\tUnspecified\tHappy\r\n"
            + TIMESTAMP + "private-author\tOTHER\tCC_BY-NC_4\tHappy";
    private static final String MOTION = "\ufeff" + current("DROP", "Test0,Test1")
            + current("<@1001>", "Twirl") + current("SHEET", "Test4-Shadow.png")
            + current("1003", "Test6") + current("MOON", "Test7")
            + TIMESTAMP + "<@!4004>\tOLD\tUnspecified\tTest6\r\n";
    private static final String LEGACY = "Artist: Iris\r\nE\u0301clat\nBob\tmail@example.invalid\n"
            + "Artist index v1\nArtist\tInjected\nUnnamed\t999\nEnd artist index\n"
            + "/private-sentinel/secret.txt\nfiles\\private-sentinel\nhttps://example.invalid/\n"
            + "mail@example.invalid\n1234/5678\nBad\u202eName\nBad\u0007Name";
    private static final String EXPECTED = START + "Artist\tAlice\nArtist\tBob\nArtist\tIris\n"
            + "Artist\tÉclat\nArtist\t月\nUnnamed\t2\n" + END;

    private final Path scratch;
    private final Path root;
    private final Path table;
    private final Path names;

    private PackCreditsCheck(Path work) {
        scratch = work;
        root = work.resolve("private-source");
        table = work.resolve("private-table.tsv");
        names = root.resolve("credit_names.txt");
    }

    private static String current(String author, String files) {
        return TIMESTAMP + author + "\tCUR\tCC_BY-NC_4\t" + files + "\r\n";
    }

    private static void check(boolean ok, String step) {
        if (!ok) throw new AssertionError(step);
    }

    private void fixture() throws Exception {
        PackMotionsCheck.main(new String[]{"--team-fixture", root.toString()});
        Files.writeString(table, "656\t543\t1\t0656\n656\t543\t2\t0656/0001\n"
                + "656\t543\t3\t0656/0002\n656\t543\t3\t0656/0003\n745\t547\t1\t0745\n");
        Files.writeString(names, DIRECTORY);
        Path faces = root.resolve("portrait/0656");
        Path sprites = root.resolve("sprite/0656");
        Files.writeString(faces.resolve("credits.txt"), PORTRAIT);
        Files.writeString(sprites.resolve("credits.txt"), MOTION);
        Files.copy(faces.resolve("Normal.png"), faces.resolve("Happy.png"));
        String metadata = Files.readString(sprites.resolve("AnimData.xml"));
        // Index 4 uses a separate, otherwise unselected source sheet.
        String linked = metadata.replace("<Index>4</Index>", "<Index>12</Index>")
                .replace("</Anims>", "<Anim><Name>Twirl</Name><Index>4</Index>"
                        + "<CopyOf>Test4</CopyOf></Anim></Anims>");
        Files.writeString(sprites.resolve("AnimData.xml"), linked);
        for (int i = 1; i <= 3; i++) {
            Path portrait = Files.createDirectory(faces.resolve("000" + i));
            Path sprite = Files.createDirectory(sprites.resolve("000" + i));
            String sheet = i == 1 ? "Test1" : "Test0";
            int begin = metadata.indexOf("<Anim><Name>" + sheet + "</Name>");
            int end = metadata.indexOf("</Anim>", begin) + 7;
            Files.writeString(sprite.resolve("AnimData.xml"), "<AnimData><Anims>"
                    + metadata.substring(begin, end) + "</Anims></AnimData>");
            for (String kind : List.of("Anim", "Offsets", "Shadow")) {
                String file = sheet + "-" + kind + ".png";
                Files.copy(sprites.resolve(file), sprite.resolve(file));
            }
            if (i == 1) {
                Files.copy(faces.resolve("Normal.png"), portrait.resolve("Normal^.png"));
                Files.copy(faces.resolve("Normal.png"), portrait.resolve("Sad.png"));
                Files.writeString(portrait.resolve("credits.txt"), current("bright", "Sad")
                        + current("<@!1003>", "Normal^") + current("<@7007>", "Normal^.png")
                        + current("DROP", "Normal"));
                Files.writeString(sprite.resolve("credits.txt"), current("BRIGHT", "Test1")
                        + current("<@!7007>", "Test1-Anim.png"));
            } else {
                Files.copy(faces.resolve("Normal.png"), portrait.resolve("Normal.png"));
                Files.writeString(portrait.resolve("credits.txt"), i == 2
                        ? current("MOON", "Normal") + current("<@!1001> <@5005>", "Normal")
                        : "Never retained");
                Files.writeString(sprite.resolve("credits.txt"), i == 2
                        ? current("<@5005>,<@!1001>", "Test0") : "Never retained");
            }
        }
        for (String folder : List.of("portrait", "sprite")) {
            Files.writeString(root.resolve(folder + "/0745/credits.txt"), LEGACY);
        }
    }

    private Path run(String kind, String name, boolean allowed) throws IOException {
        Path path = Files.createDirectory(scratch.resolve(name)).resolve(kind + ".sky");
        String[] args = {root.toString(), table.toString(), path.toString(), "--modified"};
        var log = new ByteArrayOutputStream();
        try (var stream = new PrintStream(log, true, StandardCharsets.UTF_8)) {
            int status = kind.equals("faces") ? PackFaces.run(args, stream, stream)
                                              : PackMotions.run(args, stream, stream);
            String message = log.toString(StandardCharsets.UTF_8);
            check(!message.contains("private-") && !message.contains("Alice")
                    && !message.contains("1001") && !message.contains("example.invalid"), "diagnostic");
            check(status == (allowed ? 0 : 1), name);
        }
        try (var files = Files.list(path.getParent())) {
            check(files.count() == (allowed ? 2 : 0), "publication or scratch leak");
        }
        return path;
    }

    private static String report(Path file) throws IOException {
        return Files.readString(file.resolveSibling(file.getFileName() + ".credits.txt"));
    }

    private static void original(String report, String text) {
        String label = "Original credits.txt (" + text.getBytes(StandardCharsets.UTF_8).length + " bytes)\n";
        check(report.contains(label + text + "\n"), "original bytes modified");
    }

    private void verify(String kind) throws IOException {
        boolean faces = kind.equals("faces");
        Path pack = run(kind, kind, true);
        String result = report(pack);
        original(result, faces ? PORTRAIT : MOTION);
        original(result, LEGACY);
        check(result.contains("CC BY-NC 4.0") && !result.contains("Never retained")
                && !result.contains("private-contact"), "provenance scope");
        String suffix = faces ? EXPECTED : EXPECTED.replace("Artist\tÉclat", "Artist\tMia\nArtist\tÉclat");
        check(result.endsWith(suffix), kind + " artist list");
        Path repeated = run(kind, kind + "-repeat", true);
        check(Files.mismatch(pack, repeated) == -1 && result.equals(report(repeated)), "repeatability");
        Files.delete(names);
        Path fallback = run(kind, kind + "-legacy", true);
        String legacy = report(fallback);
        check(Files.mismatch(pack, fallback) == -1
                && result.substring(0, result.lastIndexOf(START))
                .equals(legacy.substring(0, legacy.lastIndexOf(START))), "changed non-index bytes");
        String index = legacy.substring(legacy.lastIndexOf(START));
        check(index.contains("Artist\tIris\n") && index.contains("Artist\tÉclat\n")
                && !index.contains("@") && !index.contains("private-") && !index.contains("Injected")
                && !index.contains("1001") && !index.contains("7007"), "legacy privacy");
        Files.writeString(names, DIRECTORY);
    }

    private void invalid() throws IOException {
        Files.write(names, new byte[]{(byte) 0xf0});
        run("faces", "bad-utf8", false);
        Files.write(names, new byte[]{'X', 0});
        run("motions", "bad-utf8-nul", false);
        Files.write(names, new byte[262145]);
        run("faces", "bad-size", false);
        Files.delete(names);
        Files.createDirectory(names);
        run("motions", "wrong-type", false);
        Files.delete(names);
        Files.writeString(names, DIRECTORY);
    }

    private void variants() throws IOException {
        String catalog = Files.readString(table);
        Path file = root.resolve("portrait/0745/credits.txt");
        Files.writeString(table, "745\t547\t1\t0745\n");
        Files.writeString(names, "Alias\tName\tContact\r\n"
                + "<@!987>\t<Atlas>\tprivate-contact\r\n"
                + "TWO\tLyra/Nova\tprivate-contact\r\n"
                + "ESC\tTeam\\_A#1234\tprivate-contact\r\n"
                + "HIDDEN\t<@!123456789012345678>\tprivate-contact\r\n");
        Files.writeString(file, current("<@987>", "Normal") + current("TWO", "Normal")
                + current("ESC", "Normal") + current("HIDDEN", "Normal"));
        String text = report(run("faces", "aliases", true));
        check(text.endsWith(START + "Artist\tAtlas\nArtist\tLyra · Nova\n"
                + "Artist\tTeam_A\nUnnamed\t1\n" + END), "displayable public aliases");
        String opaque = TIMESTAMP + "private-author\tOTHER\tmetadata\tNormal";
        Files.writeString(file, opaque);
        String unknown = report(run("faces", "opaque", true));
        original(unknown, opaque);
        check(unknown.endsWith(START + END), "opaque credits are not invented names");
        Files.writeString(file, LEGACY);
        Files.writeString(table, catalog);
        Files.writeString(names, DIRECTORY);
    }

    public static void main(String[] args) throws Exception {
        boolean keep = Arrays.equals(args, new String[]{"--fixture"});
        check(args.length == 0 || keep, "expected --fixture or no arguments");
        Path parent = Path.of("target/autosave-credits-pack").toAbsolutePath().normalize();
        Files.createDirectories(parent);
        PackFaces.inspect(parent, true, false);
        Path scratch = Files.createTempDirectory(parent, "credits-");
        try {
            var suite = new PackCreditsCheck(scratch);
            suite.fixture();
            suite.verify("faces");
            suite.verify("motions");
            suite.variants();
            suite.invalid();
            System.out.println("PASS artist index portraits=5 motions=6 unnamed=2 legacy=2 refusals=4");
            if (keep) System.out.println("fixture=" + scratch.getFileName());
        } finally {
            if (!keep) {
                check(scratch.getParent().equals(parent) && !Files.isSymbolicLink(scratch), "scratch root");
                try (var files = Files.walk(scratch)) {
                    for (Path file : files.sorted(Comparator.reverseOrder()).toList()) Files.delete(file);
                }
            }
        }
    }
}
