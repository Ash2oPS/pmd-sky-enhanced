// Offline conversion of caller-supplied portraits. No network or player API.
import java.awt.image.BufferedImage;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.PrintStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.channels.FileChannel;
import java.nio.charset.StandardCharsets;
import java.nio.file.DirectoryStream;
import java.nio.file.Files;
import java.nio.file.LinkOption;
import java.nio.file.NoSuchFileException;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.nio.file.attribute.BasicFileAttributes;
import java.text.Normalizer;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashSet;
import java.util.Iterator;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Objects;
import java.util.Set;
import java.util.TreeMap;
import java.util.TreeSet;
import java.util.regex.Pattern;
import java.util.zip.CRC32;
import java.util.zip.DataFormatException;
import java.util.zip.Inflater;
import javax.imageio.ImageIO;
import javax.imageio.ImageReader;
import javax.imageio.stream.MemoryCacheImageInputStream;

/** Java 17, JDK modules only. See EXP-0065 for the input contract. */
public final class PackFaces {
    private static final String[] NAMES = {
        "Normal", "Happy", "Pain", "Angry", "Worried", "Sad", "Crying", "Shouting",
        "Teary-Eyed", "Determined", "Joyous", "Inspired", "Surprised", "Dizzy",
        "Special0", "Special1", "Sigh", "Stunned", "Special2", "Special3"
    };
    private static final int SIDE = 40;
    private static final int RECORD = 8 + SIDE * SIDE * 4;
    private static final int LIMIT = 20_000;
    private static final int PNG_LIMIT = 64 * 1024;
    private static final int CREDIT_LIMIT = 256 * 1024;
    private static final int REPORT_LIMIT = 16 * 1024 * 1024;
    private static final int FIRST_EXTRA = 537;
    private static final int LAST_EXTRA = 551;
    private static final Pattern ROW = Pattern.compile(
        "[1-9][0-9]{0,3}\\t(?:0|[1-9][0-9]{0,2})\\t[123]\\t[0-9]{4}(?:/[0-9]{4}){0,7}");
    private static final String ATTRIBUTION = """
        Local files supplied by the user. Source attribution follows the supplied credits.
        PMDCollab SpriteCollab https://github.com/PMDCollab/SpriteCollab
        Contributions under CC BY-NC 4.0 (CC-BY-NC-4.0) https://creativecommons.org/licenses/by-nc/4.0/
        Other rights in original characters and artwork remain with their respective owners.
        """;
    private static final LinkOption NO_LINK = LinkOption.NOFOLLOW_LINKS;

    private PackFaces() {}

    // Both local importers use this exact catalog, filesystem and image profile.
    record Row(int line, int national, int primary, int rank, String folder) {}
    private record Selected(Row source, ByteBuffer record) {}

    static final class Refusal extends IOException {
        private static final long serialVersionUID = 1L;
        Refusal(String message) { super(message); }
    }

    static void require(boolean valid, String reason) throws Refusal {
        if (!valid) throw new Refusal(reason);
    }

    public static void main(String[] args) {
        int status = run(args, System.out, System.err);
        if (status != 0) System.exit(status);
    }

    static int run(String[] args, PrintStream out, PrintStream err) {
        if (args.length != 3 && !(args.length == 4 && args[3].equals("--modified"))) {
            err.println("Usage: PackFaces ROOT CATALOG.tsv DESTINATION/faces.sky [--modified]");
            return 2;
        }
        try {
            Path root = local(args[0]);
            Path catalog = local(args[1]);
            Path target = local(args[2]);
            Summary result = publish(root, catalog, target, args.length == 4);
            out.printf(Locale.ROOT,
                    "faces=%d classic=%d altcolor=%d alternate=%d right=%d ties_first_row=%d%n",
                    result.count, result.ranks[1], result.ranks[2], result.ranks[3],
                    result.right, result.ties);
            if (result.cleanupWarning) err.println("Pack published. A private staging file may remain.");
            return 0;
        } catch (Refusal e) {
            err.println("Import refused. " + e.getMessage());
        } catch (IOException | RuntimeException e) {
            // JDK messages and stack traces can reveal private paths or supplied text.
            err.println("Import refused. Check local files, permissions, space and hard-link support.");
        }
        return 1;
    }

    static Path local(String value) throws Refusal {
        require(!value.isBlank() && !value.startsWith("//") && !value.startsWith("\\\\"),
                "Expected a local path.");
        Path path = Path.of(value);
        require(path.isAbsolute() || path.getRoot() == null, "Drive-relative path.");
        for (Path name : path) {
            require(!name.toString().equals(".."), "Parent traversal.");
        }
        Path absolute = path.toAbsolutePath().normalize();
        require(!absolute.toString().startsWith("\\\\"), "Network or device path.");
        return absolute;
    }

    // On Windows a junction can be both a directory and an 'other' file.
    // Inspect each component without following the last component of that step.
    static BasicFileAttributes inspect(Path path, boolean directory, boolean optional)
            throws IOException {
        Path component = path.getRoot();
        BasicFileAttributes a = Files.readAttributes(component, BasicFileAttributes.class, NO_LINK);
        require(!a.isOther() && !a.isSymbolicLink() && a.isDirectory(), "Unsafe filesystem root.");
        for (Path name : path) {
            component = component.resolve(name);
            try {
                a = Files.readAttributes(component, BasicFileAttributes.class, NO_LINK);
            } catch (NoSuchFileException e) {
                if (optional) return null;
                throw new Refusal("Required local file or directory missing.");
            }
            require(!a.isSymbolicLink() && !a.isOther(), "Link, junction or special file.");
            boolean folder = directory || !component.equals(path);
            require(folder ? a.isDirectory() : a.isRegularFile(), "Wrong filesystem object type.");
        }
        return a;
    }

    static byte[] read(Path file, int maximum) throws IOException {
        BasicFileAttributes before = inspect(file, false, false);
        require(before.size() > 0 && before.size() <= maximum, "Empty or oversized input.");
        byte[] bytes = new byte[(int) before.size()];
        try (FileChannel input = FileChannel.open(file, StandardOpenOption.READ, NO_LINK)) {
            ByteBuffer data = ByteBuffer.wrap(bytes);
            while (data.hasRemaining()) require(input.read(data) > 0, "Truncated input.");
            require(input.size() == bytes.length, "Input changed during import.");
        }
        BasicFileAttributes after = inspect(file, false, false);
        require(Objects.equals(before.fileKey(), after.fileKey()) && before.size() == after.size()
                && before.lastModifiedTime().equals(after.lastModifiedTime()), "Input changed during import.");
        return bytes;
    }

    static String utf8(byte[] bytes) throws Refusal {
        try {
            String s = StandardCharsets.UTF_8.newDecoder().decode(ByteBuffer.wrap(bytes)).toString();
            require(s.indexOf(0) < 0, "NUL in text.");
            return s;
        } catch (java.nio.charset.CharacterCodingException e) {
            throw new Refusal("Malformed UTF-8.");
        }
    }

    static Map<Integer, List<Row>> catalog(Path file) throws IOException {
        String text = utf8(read(file, 2 * 1024 * 1024));
        if (text.startsWith("\ufeff")) text = text.substring(1);
        Map<Integer, List<Row>> groups = new TreeMap<>();
        int[] owners = new int[LAST_EXTRA - FIRST_EXTRA + 1];
        int number = 0;
        for (Iterator<String> it = text.lines().iterator(); it.hasNext();) {
            String line = it.next();
            require(++number <= LIMIT, "Too many catalog rows.");
            require(ROW.matcher(line).matches(), "Invalid catalog row " + number + ".");
            String[] fields = line.split("\t");
            int national = Integer.parseInt(fields[0]);
            int primary = Integer.parseInt(fields[1]);
            int rank = Integer.parseInt(fields[2]);
            boolean extra = primary >= FIRST_EXTRA && primary <= LAST_EXTRA;
            require(primary <= 599 && (national <= 492 || (national <= 1025 && extra))
                    && Integer.parseInt(fields[3].substring(0, 4)) == national,
                    "Out of range or incompatible catalog row " + number + ".");
            // A species may have multiple forms and each form may have several art ranks.
            if (extra) {
                int owner = owners[primary - FIRST_EXTRA];
                require(owner == 0 || owner == national,
                        "Conflicting form at catalog row " + number + ".");
                owners[primary - FIRST_EXTRA] = national;
            }
            groups.computeIfAbsent(national * 600 + primary, key -> new ArrayList<>())
                    .add(new Row(number, national, primary, rank, fields[3]));
        }
        return groups;
    }

    private static String name(int emotion) {
        return NAMES[emotion % 20] + (emotion >= 20 ? "^" : "") + ".png";
    }

    private static Path[] images(Path folder) throws IOException {
        Path[] found = new Path[40];
        if (inspect(folder, true, true) == null) return found;
        int children = 0;
        try (DirectoryStream<Path> entries = Files.newDirectoryStream(folder)) {
            for (Path path : entries) {
                require(++children <= 2048, "Too many directory entries.");
                String filename = path.getFileName().toString();
                if (!filename.toLowerCase(Locale.ROOT).endsWith(".png")) continue;
                int emotion = 0;
                while (emotion < found.length && !filename.equals(name(emotion))) emotion++;
                require(emotion < found.length && found[emotion] == null,
                        "Unexpected or duplicate PNG name.");
                found[emotion] = path;
            }
        }
        return found;
    }

    private static final class Summary {
        final int[] ranks = new int[4];
        int count;
        int right;
        int ties;
        int scanned;
        boolean cleanupWarning;
    }

    static void write(FileChannel file, ByteBuffer data) throws IOException {
        while (data.hasRemaining()) require(file.write(data) > 0, "Short write.");
    }

    private static void note(FileChannel report, byte[] bytes) throws IOException {
        require(report.position() + bytes.length <= REPORT_LIMIT, "Credits exceed their total limit.");
        write(report, ByteBuffer.wrap(bytes));
    }

    static void note(FileChannel report, String text) throws IOException {
        note(report, text.getBytes(StandardCharsets.UTF_8));
    }

    static void attribution(FileChannel report, String title, String choices, boolean modified)
            throws IOException {
        note(report, title + "\n" + ATTRIBUTION);
        note(report, "Changes by this tool include selecting " + choices
                + " and converting PNG to straight ARGB.\n"
                + "No resizing, recoloring or automatic mirroring. Transparent pixels are stored as zero.\n");
        if (modified) {
            note(report, "The supplied files include user extractions or modifications.\n");
        }
    }

    // The local SpriteCollab table is Name, Discord (or an alias), Contact.
    // The last column is never a substitute for a missing display name.
    // Keep this shared by both packers so icons and sheets use the same IDs.
    static final class Credits {
        private static final Pattern ID = Pattern.compile("(?:<@!?(\\d{1,22})>|@?!?(\\d{1,22}))");
        private static final Pattern DATE = Pattern.compile("\\d{4}-\\d\\d-\\d\\d(?:[ T].*)?");
        private static final Pattern LIST = Pattern.compile("[,;]|\\s+&\\s+|(?<=>)\\s*(?=<@)");
        private static final Pattern LABEL = Pattern.compile(
                "(?iu)^(?:artists?|authors?|credits?|artistes?|auteurs?|crédits?|by)\\s*[:=]\\s*");
        private static final Pattern DOUBLE_NAME = Pattern.compile(
                "[\\p{L}\\p{M}\\p{N}_-]+/[\\p{L}\\p{M}\\p{N}_-]+");
        private static final Pattern PRIVATE = Pattern.compile(
                "(?i)@|\\\\|://|www\\.|mailto:|discord\\.gg/|(?:^|\\s)(?:/|[a-z]:/|\\.\\.?/)"
                + "|/\\.\\./|\\d{15,}|[\\p{Cc}\\p{Cf}\\p{Zl}\\p{Zp}]");
        private final FileChannel report;
        private final Map<String, String> labels = new TreeMap<>(String.CASE_INSENSITIVE_ORDER);
        private final Set<String> artists = new TreeSet<>(String.CASE_INSENSITIVE_ORDER);
        private final Set<String> unnamed = new HashSet<>();

        Credits(Path root, FileChannel report) throws IOException {
            this.report = report;
            Path file = root.resolve("credit_names.txt");
            if (inspect(file, false, true) == null) return;
            String table = withoutBom(utf8(read(file, CREDIT_LIMIT)));
            boolean reversed = false;
            for (var it = table.lines().iterator(); it.hasNext();) {
                String[] fields = it.next().split("\t", 3);
                if (fields.length < 2) continue;
                String first = fields[0].strip(), second = fields[1].strip();
                if (first.equalsIgnoreCase("Name") && keyHeader(second)) {
                    reversed = false;
                    continue;
                }
                if (second.equalsIgnoreCase("Name") && keyHeader(first)) {
                    reversed = true;
                    continue;
                }
                boolean swap = reversed || (ID.matcher(first).matches() && !ID.matcher(second).matches());
                String identifier = swap ? first : second;
                if (identifier.isEmpty() || identifier.length() > 256) continue;
                String display = safeName(swap ? second : first);
                labels.merge(key(identifier), display, (old, value) -> old.isEmpty() ? value : old);
                require(labels.size() <= LIMIT, "Too many artist keys.");
            }
        }

        private static boolean keyHeader(String field) {
            return field.equalsIgnoreCase("Discord") || field.equalsIgnoreCase("Alias")
                    || field.equalsIgnoreCase("ID");
        }

        private static String withoutBom(String text) {
            return text.startsWith("\ufeff") ? text.substring(1) : text;
        }

        private static String key(String value) {
            var id = ID.matcher(value);
            if (id.matches()) return "@" + (id.group(1) == null ? id.group(2) : id.group(1));
            return Normalizer.normalize(value, Normalizer.Form.NFC);
        }

        private static String safeName(String value) {
            if (value.length() > 256) return "";
            String name = Normalizer.normalize(value.strip(), Normalizer.Form.NFC)
                    .replace("\\_", "_").replaceFirst("#[0-9]{4}$", "").strip();
            if (name.length() >= 2 && ((name.startsWith("\"") && name.endsWith("\""))
                    || (name.startsWith("<") && name.endsWith(">")))) {
                name = name.substring(1, name.length() - 1).strip();
            }
            // Some published aliases use angle brackets, escaped underscores
            // or two stage names separated by a slash. No path reaches the UI.
            if (DOUBLE_NAME.matcher(name).matches()) name = name.replace("/", " · ");
            if (name.isBlank() || ID.matcher(name).matches() || PRIVATE.matcher(name).find()
                    || name.contains("/") || name.contains("<") || name.contains(">")
                    || DATE.matcher(name).matches() || name.equalsIgnoreCase("Artist index v1")
                    || name.equalsIgnoreCase("End artist index")) return "";
            return name;
        }

        private void credit(String author, boolean current) throws Refusal {
            if (author.length() > 1024) return;
            String field = author.strip();
            if (current && field.isEmpty()) unnamed.add("");
            // A registered alias wins over list punctuation in that alias.
            String[] keys = labels.containsKey(key(field)) ? new String[]{field} : LIST.split(field);
            for (String token : keys) {
                String raw = token.strip();
                if (raw.length() > 256 || raw.isEmpty()) continue;
                String id = key(raw);
                String display = labels.get(id);
                if (display == null) display = raw.contains("/") ? "" : safeName(raw);
                if (!display.isEmpty()) {
                    artists.add(display);
                } else if (current || labels.containsKey(id) || raw.startsWith("<@")) {
                    unnamed.add(id.toLowerCase(Locale.ROOT));
                }
            }
            require(artists.size() + unnamed.size() <= LIMIT, "Too many contributor names.");
        }

        // The fifth PMDCollab column names changed expressions or animations.
        // Exact matches distinguish flipped portraits and animation aliases.
        private static boolean contributes(String scope, Set<String> retained) {
            if (scope.isBlank()) return true;
            for (String part : scope.split(",")) {
                String name = part.strip().toLowerCase(Locale.ROOT);
                if (name.equals("*") || name.equals("all") || name.equals("unspecified")) return true;
                if (name.endsWith(".png")) name = name.substring(0, name.length() - 4);
                for (String suffix : List.of("-anim", "-offsets", "-shadow")) {
                    if (name.endsWith(suffix)) name = name.substring(0, name.length() - suffix.length());
                }
                if (retained.contains(name)) return true;
            }
            return false;
        }

        private void collect(String text, Set<String> retained) throws Refusal {
            for (var it = withoutBom(text).lines().iterator(); it.hasNext();) {
                String line = it.next();
                if (line.isBlank()) continue;
                String[] fields = line.split("\t", 6);
                if (fields.length >= 3) {
                    if (fields[2].strip().equalsIgnoreCase("CUR")
                            && (fields.length < 5 || contributes(fields[4], retained))) {
                        credit(fields[1], true);
                    }
                    // OLD entries and unknown schemas survive in the raw block only.
                } else if (fields.length == 2 && DATE.matcher(fields[0].strip()).matches()) {
                    credit(fields[1], true);
                } else if (fields.length == 2 && (fields[0].equals("Artist") || fields[0].equals("Unnamed"))) {
                    // A marker inside a supplied text block is never an index entry.
                    continue;
                } else {
                    // Older folders may only have one display name per line,
                    // optionally followed by a tab and a contact or year.
                    credit(LABEL.matcher(fields[0].strip()).replaceFirst(""), false);
                }
            }
        }

        void notice(String text) throws IOException {
            note(report, text);
        }

        void source(Path area, Row row, String kept, Set<String> retained) throws IOException {
            byte[] raw;
            try {
                raw = read(area.resolve(row.folder).resolve("credits.txt"), CREDIT_LIMIT);
                String text = utf8(raw);
                require(!text.replace("\ufeff", "").isBlank(), "Empty credits.");
                collect(text, retained);
            } catch (Refusal e) {
                throw new Refusal("Credits at catalog row " + row.line + ". " + e.getMessage());
            }
            note(report, "\nSource " + area.getFileName() + "/" + row.folder + "/. National " + row.national
                    + ", primary " + row.primary + ", rank " + row.rank + ".\nFiles" + kept
                    + "\nOriginal credits.txt (" + raw.length + " bytes)\n");
            note(report, raw);
            note(report, "\n");
        }

        void finish() throws IOException {
            // Always append the terminal block, even if an old credit file was opaque.
            note(report, "\nArtist index v1\n");
            for (String artist : artists) note(report, "Artist\t" + artist + "\n");
            if (!unnamed.isEmpty()) note(report, "Unnamed\t" + unnamed.size() + "\n");
            note(report, "End artist index\n");
        }
    }

    private static void group(List<Row> rows, Path portraits, FileChannel pack, Credits credits,
            Summary summary) throws IOException {
        // Stable ordering retains the declared preference within each rank.
        rows.sort(Comparator.comparingInt(Row::rank).reversed());
        Selected[] choices = new Selected[40];
        Row[][] first = new Row[4][40];
        for (Row row : rows) {
            try {
                Path[] files = images(portraits.resolve(row.folder));
                for (int e = 0; e < files.length; e++) {
                    if (files[e] == null) continue;
                    require(++summary.scanned <= 80_000, "Too many candidate images.");
                    ByteBuffer record;
                    try {
                        record = decode(read(files[e], PNG_LIMIT), row, e);
                    } catch (Refusal bad) {
                        throw new Refusal(name(e) + " rejected. " + bad.getMessage());
                    }
                    Row prior = first[row.rank][e];
                    if (prior != null) {
                        summary.ties++;
                        credits.notice("Tie for " + name(e) + " at rank " + row.rank + ". Catalog row "
                                + prior.line + " precedes row " + row.line + ".\n");
                    } else {
                        first[row.rank][e] = row;
                    }
                    if (choices[e] == null) choices[e] = new Selected(row, record);
                }
            } catch (Refusal e) {
                throw new Refusal("Catalog row " + row.line + ". " + e.getMessage());
            }
        }
        for (Row row : rows) {
            StringBuilder kept = new StringBuilder();
            Set<String> retained = new HashSet<>();
            for (int e = 0; e < choices.length; e++) {
                if (choices[e] != null && choices[e].source == row) {
                    String file = name(e);
                    kept.append(' ').append(file);
                    retained.add(file.substring(0, file.length() - 4).toLowerCase(Locale.ROOT));
                }
            }
            if (!kept.isEmpty()) credits.source(portraits, row, kept.toString(), retained);
        }
        for (int e = 0; e < choices.length; e++) {
            Selected choice = choices[e];
            if (choice == null) continue;
            require(++summary.count <= LIMIT, "More than 20000 records.");
            summary.ranks[choice.source.rank]++;
            if (e >= 20) summary.right++;
            write(pack, choice.record);
        }
    }

    private static FileChannel sink(Path path) throws IOException {
        return FileChannel.open(path, StandardOpenOption.WRITE, NO_LINK);
    }

    private static boolean discard(Path path) {
        try {
            if (path != null && inspect(path, false, true) != null) Files.delete(path);
            return true;
        } catch (IOException | RuntimeException e) {
            // The final files, if published, are already complete. Never
            // misreport successful publication as a retryable import failure.
            return false;
        }
    }

    @FunctionalInterface
    interface Writer {
        void write(FileChannel data, FileChannel notes) throws IOException;
    }

    static boolean publishPair(Path target, Writer body) throws IOException {
        Path destination = target.getParent();
        require(destination != null, "A new output file is required.");
        inspect(destination, true, false);
        Path credits = target.resolveSibling(target.getFileName() + ".credits.txt");
        require(inspect(target, false, true) == null && inspect(credits, false, true) == null,
                "Output or credits already exist.");
        boolean clean;
        Path data = Files.createTempFile(destination, ".pack-", ".part");
        Path notes = null;
        try {
            notes = Files.createTempFile(destination, ".credits-", ".part");
            try (FileChannel pack = sink(data); FileChannel report = sink(notes)) {
                body.write(pack, report);
                report.force(true);
                pack.force(true);
            }
            // Same-directory hard links publish only complete files and never
            // replace an existing name, including in a concurrent import.
            inspect(data, false, false);
            inspect(notes, false, false);
            Files.createLink(credits, notes);
            try {
                Files.createLink(target, data);
            } catch (IOException | RuntimeException e) {
                if (inspect(credits, false, true) != null && Files.isSameFile(credits, notes)) {
                    Files.delete(credits);
                }
                throw e;
            }
        } finally {
            clean = discard(notes) & discard(data);
        }
        return clean;
    }

    private static Summary publish(Path root, Path catalog, Path target, boolean modified)
            throws IOException {
        Path portraits = root.resolve("portrait");
        inspect(portraits, true, false);
        Map<Integer, List<Row>> groups = catalog(catalog);
        Summary summary = new Summary();
        summary.cleanupWarning = !publishPair(target, (pack, report) -> {
            write(pack, ByteBuffer.wrap("SKYFACE1".getBytes(StandardCharsets.US_ASCII)));
            write(pack, ByteBuffer.allocate(4));
            attribution(report, "SKYFACE1 local portrait credits", "expressions", modified);
            Credits credits = new Credits(root, report);
            for (List<Row> rows : groups.values()) group(rows, portraits, pack, credits, summary);
            require(summary.count > 0, "No supported portraits found.");
            credits.finish();
            require(pack.size() == 12L + (long) summary.count * RECORD, "Unexpected file size.");
            pack.position(8);
            write(pack, ByteBuffer.allocate(4).order(ByteOrder.LITTLE_ENDIAN)
                    .putInt(summary.count).flip());
        });
        return summary;
    }

    private record Png(byte[] bytes, int indexedColors, boolean gray) {}

    // Bound the complete scanline stream independently of ImageIO. Empty
    // Adam7 passes contribute neither scanline bytes nor filter markers.
    private static void scanlines(byte[] compressed, int bits, boolean interlaced, int w, int h)
            throws IOException {
        int[][] passes = interlaced
                ? new int[][] {
                    {(w + 7) / 8, (h + 7) / 8}, {(w + 3) / 8, (h + 7) / 8},
                    {(w + 3) / 4, (h + 3) / 8}, {(w + 1) / 4, (h + 3) / 4},
                    {(w + 1) / 2, (h + 1) / 4}, {w / 2, (h + 1) / 2}, {w, h / 2}
                }
                : new int[][] {{w, h}};
        int length = 0;
        for (int[] pass : passes) {
            if (pass[0] > 0) length += pass[1] * (1 + (pass[0] * bits + 7) / 8);
        }
        byte[] raw = new byte[length + 1];
        Inflater z = new Inflater();
        try {
            z.setInput(compressed);
            int n = 0;
            while (!z.finished() && n < raw.length) {
                int got = z.inflate(raw, n, raw.length - n);
                require(got > 0 || z.finished(), "Truncated PNG stream.");
                n += got;
            }
            require(z.finished() && n == length && z.getRemaining() == 0, "Wrong PNG stream length.");
        } catch (DataFormatException e) {
            throw new Refusal("Invalid PNG compression.");
        } finally {
            z.end();
        }
        int at = 0;
        for (int[] pass : passes) {
            if (pass[0] == 0) continue;
            for (int row = 0; row < pass[1]; row++) {
                require((raw[at] & 255) <= 4, "Invalid PNG filter.");
                at += 1 + (pass[0] * bits + 7) / 8;
            }
        }
    }

    // Check framing, chunk CRCs and the static image profile before invoking
    // ImageIO. Exclude compressed metadata and other nonessential chunks.
    private static Png validate(byte[] bytes, int width, int height) throws IOException {
        ByteBuffer b = ByteBuffer.wrap(bytes);
        require(b.remaining() >= 45 && b.getLong() == 0x89504e470d0a1a0aL, "Expected PNG.");
        ByteArrayOutputStream clean = new ByteArrayOutputStream(bytes.length);
        clean.write(bytes, 0, 8);
        ByteArrayOutputStream compressed = new ByteArrayOutputStream();
        CRC32 crc = new CRC32();
        int depth = 0, color = -1, palette = 0, bits = 0, chunks = 0;
        boolean transparency = false, started = false, ended = false, interlaced = false;
        while (b.hasRemaining()) {
            require(b.remaining() >= 12 && ++chunks <= 256, "Invalid PNG chunk framing.");
            int offset = b.position();
            int size = b.getInt();
            require(size >= 0 && size <= b.remaining() - 8, "Invalid PNG chunk size.");
            String tag = new String(bytes, offset + 4, 4, StandardCharsets.US_ASCII);
            require(tag.matches("[A-Za-z]{2}[A-Z][A-Za-z]"), "Invalid PNG chunk identifier.");
            crc.reset();
            crc.update(bytes, offset + 4, size + 4);
            require((int) crc.getValue() == b.getInt(offset + 8 + size), "PNG checksum mismatch.");
            b.position(offset + size + 12);
            if (started && !tag.equals("IDAT")) ended = true;
            require(chunks != 1 || tag.equals("IHDR"), "Expected PNG header first.");
            int at = offset + 8;
            switch (tag) {
                case "IHDR" -> {
                    require(chunks == 1 && size == 13 && b.getInt(at) == width
                            && b.getInt(at + 4) == height, "Unexpected PNG dimensions.");
                    depth = bytes[at + 8] & 255;
                    color = bytes[at + 9] & 255;
                    int channels = switch (color) {
                        case 0, 3 -> 1;
                        case 2 -> 3;
                        case 4 -> 2;
                        case 6 -> 4;
                        default -> 0;
                    };
                    require(channels > 0 && (depth == 8 || (channels == 1
                            && (depth == 1 || depth == 2 || depth == 4)))
                            && bytes[at + 10] == 0 && bytes[at + 11] == 0
                            && (bytes[at + 12] & 255) < 2, "Unsupported PNG header.");
                    bits = channels * depth;
                    interlaced = bytes[at + 12] == 1;
                }
                case "PLTE" -> {
                    require(!started && !transparency && palette == 0 && size >= 3 && size <= 768
                            && size % 3 == 0 && color != 0 && color != 4
                            && (color != 3 || size / 3 <= 1 << depth), "Invalid PNG palette.");
                    palette = size / 3;
                }
                case "tRNS" -> {
                    require(!started && !transparency && switch (color) {
                        case 0 -> size == 2 && (b.getShort(at) & 65535) < 1 << depth;
                        case 2 -> size == 6 && (bytes[at] | bytes[at + 2] | bytes[at + 4]) == 0;
                        case 3 -> size > 0 && size <= palette;
                        default -> false;
                    }, "Invalid PNG transparency.");
                    transparency = true;
                }
                case "IDAT" -> {
                    require(!ended && (color != 3 || palette > 0), "Invalid PNG data order.");
                    started = true;
                    compressed.write(bytes, at, size);
                }
                case "IEND" -> {
                    require(started && size == 0 && !b.hasRemaining(), "Invalid PNG end.");
                    clean.write(bytes, offset, 12);
                    scanlines(compressed.toByteArray(), bits, interlaced, width, height);
                    return new Png(clean.toByteArray(), color == 3 ? palette : 0, color == 0 || color == 4);
                }
                case "acTL", "fcTL", "fdAT" -> throw new Refusal("Animated PNG.");
                default -> {
                    require(Character.isLowerCase(tag.charAt(0)), "Unknown critical PNG chunk.");
                    continue;
                }
            }
            clean.write(bytes, offset, size + 12);
        }
        throw new Refusal("Missing PNG end.");
    }

    static int[] raster(byte[] bytes, int width, int height) throws IOException {
        require(width > 0 && width <= 4096 && height > 0 && height <= 4096
                && width * height <= 4_194_304 && bytes.length <= 16 * 1024 * 1024, "Oversized PNG.");
        Png png = validate(bytes, width, height);
        Iterator<ImageReader> readers = ImageIO.getImageReadersByFormatName("png");
        require(readers.hasNext(), "PNG reader unavailable.");
        ImageReader reader = readers.next();
        BufferedImage image;
        try (MemoryCacheImageInputStream in = new MemoryCacheImageInputStream(
                new ByteArrayInputStream(png.bytes))) {
            require(reader.getClass().getModule() == ImageIO.class.getModule(), "Expected the JDK PNG reader.");
            reader.setInput(in, true, true);
            image = reader.read(0);
        } finally {
            reader.dispose();
        }
        int[] pixels = new int[width * height];
        for (int y = 0; y < height; y++) {
            for (int x = 0; x < width; x++) {
                if (png.indexedColors > 0) {
                    require(image.getRaster().getSample(x, y, 0) < png.indexedColors,
                            "Palette index out of bounds.");
                }
                int argb = image.getRGB(x, y);
                int alpha = argb >>> 24;
                require(alpha == 0 || alpha == 255, "Expected binary alpha.");
                if (png.gray && image.getRaster().getNumBands() < 3) {
                    // The JDK's default grayscale ColorSpace can change the
                    // brightness of raw samples when converting to sRGB.
                    int bits = image.getSampleModel().getSampleSize(0);
                    int gray = image.getRaster().getSample(x, y, 0) * 255 / ((1 << bits) - 1);
                    argb = (alpha << 24) | gray * 0x010101;
                }
                pixels[y * width + x] = alpha == 0 ? 0 : argb;
            }
        }
        return pixels;
    }

    private static ByteBuffer decode(byte[] bytes, Row row, int emotion) throws IOException {
        ByteBuffer record = ByteBuffer.allocate(RECORD).order(ByteOrder.LITTLE_ENDIAN);
        record.putShort((short) row.national).putShort((short) row.primary)
                .put((byte) emotion).put((byte) row.rank).putShort((short) 0);
        boolean visible = false;
        for (int argb : raster(bytes, SIDE, SIDE)) {
            visible |= argb != 0;
            record.putInt(argb);
        }
        require(visible, "Fully transparent portrait.");
        return record.flip();
    }
}
