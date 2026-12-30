// Offline conversion of caller-supplied sprite sheets. No network or player API.
import java.io.IOException;
import java.io.PrintStream;
import java.io.StringReader;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.channels.FileChannel;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashMap;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;
import java.util.regex.Pattern;
import javax.xml.XMLConstants;
import javax.xml.parsers.DocumentBuilderFactory;
import javax.xml.parsers.ParserConfigurationException;
import org.w3c.dom.Element;
import org.w3c.dom.Node;
import org.xml.sax.InputSource;
import org.xml.sax.SAXException;
import org.xml.sax.SAXParseException;
import org.xml.sax.helpers.DefaultHandler;

/** Java 17, JDK modules only. See EXP-0069 for the supported motion subset. */
public final class PackMotions {
    private static final int LIMIT = 20_000;
    private static final int MAX_BYTES = 128 * 1024 * 1024;
    private static final int MAX_XML = 256 * 1024;
    private static final int MAX_PNG = 5 * 1024 * 1024;
    private static final List<Integer> TEAM_INDICES = List.of(0, 1, 6, 7);
    private static final String[] SUFFIX = {"-Anim.png", "-Offsets.png", "-Shadow.png"};
    private static final Pattern NAME = Pattern.compile("[A-Za-z][A-Za-z0-9]{0,31}");
    private static final Pattern NUMBER = Pattern.compile("[0-9]{1,5}");

    private PackMotions() {}

    private static final class Summary {
        final int[] ranks = new int[4];
        int count;
        int poses;
        int ties;
        int scanned;
        int absent;
        int excluded;
        long bytes;
    }

    private record Sheet(String name, int width, int height, int[] ends) {}
    private record Decl(String name, int index, String alias, Sheet sheet) {}
    private record Choice(PackFaces.Row row, Decl animation, Sheet source) {}

    private static void require(boolean valid, String reason) throws PackFaces.Refusal {
        PackFaces.require(valid, reason);
    }

    public static void main(String[] args) {
        int status = run(args, System.out, System.err);
        if (status != 0) System.exit(status);
    }

    static int run(String[] args, PrintStream out, PrintStream err) {
        Set<String> flags = new HashSet<>();
        for (int i = 3; i < args.length; i++) flags.add(args[i]);
        if (flags.size() != args.length - 3 || !Set.of("--modified", "--team").containsAll(flags)) {
            err.println("Usage: PackMotions ROOT CATALOG.tsv DESTINATION/motions.sky [--modified] [--team]");
            return 2;
        }
        try {
            Path root = PackFaces.local(args[0]);
            Path sprites = root.resolve("sprite");
            PackFaces.inspect(sprites, true, false);
            var groups = PackFaces.catalog(PackFaces.local(args[1]));
            Summary result = new Summary();
            boolean clean = PackFaces.publishPair(PackFaces.local(args[2]), (pack, report) -> {
                put(pack, ByteBuffer.wrap("SKYMOTN1".getBytes(StandardCharsets.US_ASCII)));
                put(pack, ByteBuffer.allocate(4));
                PackFaces.attribution(report, "SKYMOTN1 local sprite credits",
                        "motions and trimming fully transparent margins", flags.contains("--modified"));
                var credits = new PackFaces.Credits(root, report);
                for (var rows : groups.values()) {
                    group(sprites, rows, pack, credits, result, flags.contains("--team"));
                }
                require(result.count > 0, "No supported animations found.");
                credits.finish();
                result.bytes = pack.position();
                require(pack.size() == result.bytes, "Unexpected file size.");
                pack.position(8);
                put(pack, buffer(4).putInt(result.count).flip());
            });
            out.printf(Locale.ROOT,
                    "motions=%d poses=%d bytes=%d classic=%d altcolor=%d alternate=%d "
                    + "ties_first_row=%d missing_sets=%d excluded_indices=%d%n",
                    result.count, result.poses, result.bytes, result.ranks[1], result.ranks[2],
                    result.ranks[3], result.ties, result.absent, result.excluded);
            if (!clean) err.println("Pack published. A private staging file may remain.");
            return 0;
        } catch (PackFaces.Refusal e) {
            err.println("Import refused. " + e.getMessage());
        } catch (IOException | RuntimeException e) {
            err.println("Import refused. Check local files, permissions, space and hard-link support.");
        }
        return 1;
    }

    private static ByteBuffer buffer(int bytes) {
        return ByteBuffer.allocate(bytes).order(ByteOrder.LITTLE_ENDIAN);
    }

    private static void put(FileChannel pack, ByteBuffer bytes) throws IOException {
        require(pack.position() + bytes.remaining() <= MAX_BYTES, "Pack exceeds 128 MiB.");
        PackFaces.write(pack, bytes);
    }

    // Only the WAN indices verified against the live pose reader have a consumer.
    private static boolean supported(int index) {
        return index == 4 || TEAM_INDICES.contains(index);
    }

    private static Element document(byte[] bytes) throws IOException {
        String xml = PackFaces.utf8(bytes);
        if (xml.startsWith("\ufeff")) xml = xml.substring(1);
        try {
            var factory = DocumentBuilderFactory.newDefaultInstance();
            factory.setFeature(XMLConstants.FEATURE_SECURE_PROCESSING, true);
            factory.setFeature("http://apache.org/xml/features/disallow-doctype-decl", true);
            factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_DTD, "");
            factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_SCHEMA, "");
            factory.setAttribute("jdk.xml.maxElementDepth", "8");
            factory.setAttribute("jdk.xml.maxXMLNameLimit", "64");
            factory.setXIncludeAware(false);
            factory.setExpandEntityReferences(false);
            var parser = factory.newDocumentBuilder();
            parser.setEntityResolver((id, url) -> { throw new SAXException(); });
            parser.setErrorHandler(new DefaultHandler() {
                @Override public void warning(SAXParseException e) throws SAXException { throw e; }
                @Override public void error(SAXParseException e) throws SAXException { throw e; }
                @Override public void fatalError(SAXParseException e) throws SAXException { throw e; }
            });
            var doc = parser.parse(new InputSource(new StringReader(xml)));
            require(doc.getXmlEncoding() == null || doc.getXmlEncoding().equalsIgnoreCase("UTF-8"),
                    "Expected UTF-8 XML.");
            var top = children(doc, "AnimData", 1);
            require(top.size() == 1, "Missing AnimData.");
            return top.get(0);
        } catch (ParserConfigurationException | SAXException e) {
            throw new PackFaces.Refusal("Malformed or unsupported AnimData.xml.");
        }
    }

    private static List<Element> children(Node parent, String name, int limit) throws IOException {
        List<Element> result = new ArrayList<>();
        for (Node node = parent.getFirstChild(); node != null; node = node.getNextSibling()) {
            if (node.getNodeType() == Node.COMMENT_NODE
                    || (node.getNodeType() == Node.TEXT_NODE && node.getNodeValue().isBlank())) continue;
            require(node instanceof Element && !node.hasAttributes() && result.size() < limit
                    && (name == null || name.equals(node.getNodeName())), "Invalid XML structure.");
            result.add((Element) node);
        }
        return result;
    }

    private static Map<String, Element> fields(Element parent, String... allowed) throws IOException {
        Set<String> names = Set.of(allowed);
        Map<String, Element> result = new HashMap<>();
        for (Element el : children(parent, null, allowed.length)) {
            require(names.contains(el.getTagName()) && result.put(el.getTagName(), el) == null,
                    "Unknown or duplicate XML field.");
        }
        return result;
    }

    private static String text(Element el) throws IOException {
        require(el != null && el.getChildNodes().getLength() == 1
                && el.getFirstChild().getNodeType() == Node.TEXT_NODE, "Missing or invalid XML field.");
        return el.getTextContent().strip();
    }

    private static int number(Element el, int low, int high) throws IOException {
        String value = text(el);
        require(NUMBER.matcher(value).matches(), "Expected an unsigned decimal XML field.");
        int n = Integer.parseInt(value);
        require(n >= low && n <= high, "XML number out of bounds.");
        return n;
    }

    private static Decl animation(Element el) throws IOException {
        var f = fields(el, "Name", "Index", "CopyOf", "FrameWidth", "FrameHeight",
                "Durations", "RushFrame", "HitFrame", "ReturnFrame");
        String name = text(f.get("Name"));
        require(NAME.matcher(name).matches(), "Invalid animation name.");
        int index = f.containsKey("Index") ? number(f.get("Index"), 0, 43) : -1;
        if (f.containsKey("CopyOf")) {
            String alias = text(f.get("CopyOf"));
            require(NAME.matcher(alias).matches() && f.size() == (index < 0 ? 2 : 3),
                    "Invalid CopyOf declaration.");
            return new Decl(name, index, alias, null);
        }
        int width = number(f.get("FrameWidth"), 2, 4096);
        int height = number(f.get("FrameHeight"), 2, 4096);
        require(((width | height) & 1) == 0, "Expected even frame dimensions.");
        require(f.containsKey("Durations"), "Missing durations.");
        var ticks = children(f.get("Durations"), "Duration", 256);
        require(!ticks.isEmpty(), "Empty durations.");
        int[] ends = new int[ticks.size()];
        int sum = 0;
        for (int i = 0; i < ends.length; i++) {
            sum += number(ticks.get(i), 1, 65535);
            require(sum <= 65535, "Cumulative duration overflow.");
            ends[i] = sum;
        }
        for (String key : List.of("RushFrame", "HitFrame", "ReturnFrame")) {
            if (f.containsKey(key)) number(f.get(key), 0, ends.length - 1);
        }
        return new Decl(name, index, null, new Sheet(name, width, height, ends));
    }

    private static Map<String, Decl> declarations(byte[] bytes) throws IOException {
        var root = fields(document(bytes), "ShadowSize", "Anims");
        if (root.containsKey("ShadowSize")) number(root.get("ShadowSize"), 0, 2);
        require(root.containsKey("Anims"), "Missing Anims.");
        var entries = children(root.get("Anims"), "Anim", 44);
        require(!entries.isEmpty(), "Empty Anims.");
        Map<String, Decl> result = new LinkedHashMap<>();
        Set<String> names = new HashSet<>();
        Set<Integer> indices = new HashSet<>();
        for (Element el : entries) {
            Decl anim = animation(el);
            require(names.add(anim.name.toLowerCase(Locale.ROOT)), "Duplicate animation name.");
            require(anim.index < 0 || indices.add(anim.index), "Duplicate animation index.");
            result.put(anim.name, anim);
        }
        for (Decl anim : result.values()) {
            if (anim.alias == null) continue;
            Decl source = result.get(anim.alias);
            require(source != null && source.sheet != null, "Missing or chained CopyOf target.");
        }
        return result;
    }

    private static boolean present(Map<String, String> files, String name) throws IOException {
        String actual = files.get(name.toLowerCase(Locale.ROOT));
        require(actual == null || actual.equals(name), "Unexpected file name case.");
        return actual != null;
    }

    private static int sheets(Map<String, String> files, String name) throws IOException {
        int count = 0;
        for (String suffix : SUFFIX) if (present(files, name + suffix)) count++;
        return count;
    }

    private static List<Choice> candidates(Path folder, PackFaces.Row row, Summary result)
            throws IOException {
        if (PackFaces.inspect(folder, true, true) == null) return List.of();
        Map<String, String> files = new HashMap<>();
        boolean png = false;
        try (var entries = Files.newDirectoryStream(folder)) {
            for (Path path : entries) {
                String filename = path.getFileName().toString();
                String key = filename.toLowerCase(Locale.ROOT);
                require(files.size() < 2048 && files.put(key, filename) == null,
                        "Duplicate file name or oversized directory.");
                png |= key.endsWith(".png");
            }
        }
        if (!present(files, "AnimData.xml")) {
            require(!png, "Missing AnimData.xml.");
            return List.of();
        }
        var entries = declarations(PackFaces.read(folder.resolve("AnimData.xml"), MAX_XML));
        List<Choice> found = new ArrayList<>();
        for (Decl anim : entries.values()) {
            if (!supported(anim.index)) {
                result.excluded++;
                continue;
            }
            Sheet source = anim.sheet;
            if (source == null) {
                require(sheets(files, anim.name) == 0, "CopyOf has its own files.");
                source = entries.get(anim.alias).sheet;
            }
            int count = sheets(files, source.name);
            if (count == 0) {
                result.absent++;
                continue;
            }
            require(count == SUFFIX.length, "Incomplete image set for index " + anim.index + ".");
            require(++result.scanned <= 40_000, "Too many candidate animations.");
            found.add(new Choice(row, anim, source));
        }
        return found;
    }

    private static void group(Path sprites, List<PackFaces.Row> rows, FileChannel pack,
            PackFaces.Credits credits, Summary result, boolean team) throws IOException {
        rows.sort(Comparator.comparingInt(PackFaces.Row::rank).reversed());
        Map<Integer, Choice> winners = new TreeMap<>();
        Map<Integer, Integer> first = new HashMap<>();
        for (var row : rows) {
            List<Choice> found;
            try {
                found = candidates(sprites.resolve(row.folder()), row, result);
            } catch (PackFaces.Refusal e) {
                throw new PackFaces.Refusal("Catalog row " + row.line() + ". " + e.getMessage());
            }
            for (var candidate : found) {
                int index = candidate.animation.index;
                Integer prior = first.putIfAbsent(44 * row.rank() + index, row.line());
                if (prior != null) {
                    result.ties++;
                    credits.notice("Tie for index " + index + " at rank " + row.rank()
                            + ". Catalog row " + prior + " precedes row " + row.line() + ".\n");
                }
                // Validate lower-ranked input too. Never retain all sheets in memory.
                if (winners.putIfAbsent(index, candidate) != null) encode(sprites, candidate, null, false);
            }
        }
        if (team) {
            for (int index : TEAM_INDICES) {
                require(winners.containsKey(index),
                        "Catalog row " + rows.get(0).line() + ". Missing team index " + index + ".");
            }
        }
        for (var row : rows) {
            StringBuilder kept = new StringBuilder();
            Set<String> retained = new HashSet<>();
            for (Choice chosen : winners.values()) {
                if (chosen.row != row) continue;
                // A CopyOf keeps both the animation declaration and the source sheet.
                retained.add(chosen.animation.name.toLowerCase(Locale.ROOT));
                retained.add(chosen.source.name.toLowerCase(Locale.ROOT));
                retained.add("animdata.xml");
                if (kept.isEmpty()) kept.append(" AnimData.xml");
                kept.append("\nIndex ").append(chosen.animation.index).append(" (")
                        .append(chosen.animation.name).append(")");
                for (String suffix : SUFFIX) kept.append(' ').append(chosen.source.name).append(suffix);
            }
            if (!kept.isEmpty()) credits.source(sprites, row, kept.toString(), retained);
        }
        for (Choice chosen : winners.values()) {
            require(++result.count <= LIMIT, "More than 20000 animations.");
            result.poses += encode(sprites, chosen, pack, team && TEAM_INDICES.contains(chosen.animation.index));
            result.ranks[chosen.row.rank()]++;
        }
    }

    private static int encode(Path sprites, Choice chosen, FileChannel pack, boolean eightDirections)
            throws IOException {
        Sheet sheet = chosen.source;
        int frames = sheet.ends.length;
        int width = sheet.width * frames;
        try {
            require(sheet.width <= 128 && sheet.height <= 128 && frames <= 64 && width <= 4096,
                    "Unsupported frame dimensions or count.");
            Path folder = sprites.resolve(chosen.row.folder());
            byte[] data = PackFaces.read(folder.resolve(sheet.name + SUFFIX[0]), MAX_PNG);
            require(data.length >= 24, "Truncated PNG.");
            int height = ByteBuffer.wrap(data).getInt(20);
            require((height == sheet.height || height == sheet.height * 8)
                    && width * height <= 1_048_576, "Expected one or eight rows within the pixel limit.");
            int directions = height / sheet.height;
            require(!eightDirections || directions == 8, "Team animation requires eight directions.");
            int[] pixels = PackFaces.raster(data, width, height);
            int[] offsets = markers(folder, sheet, 1, width, height);
            int[] shadow = markers(folder, sheet, 2, width, height);
            if (pack != null) {
                ByteBuffer header = buffer(8 + frames * 2);
                header.putShort((short) chosen.row.national()).putShort((short) chosen.row.primary())
                        .put((byte) chosen.animation.index).put((byte) chosen.row.rank())
                        .put((byte) directions).put((byte) frames);
                for (int end : sheet.ends) header.putShort((short) end);
                put(pack, header.flip());
            }
            ByteBuffer pose = buffer(4 + sheet.width * sheet.height * 4);
            for (int d = 0; d < directions; d++) {
                for (int i = 0; i < frames; i++) {
                    int start = d * sheet.height * width + i * sheet.width;
                    frame(sheet, start, width, pixels, offsets, shadow, pose.clear());
                    if (pack != null) put(pack, pose.flip());
                }
            }
            return directions * frames;
        } catch (PackFaces.Refusal e) {
            throw new PackFaces.Refusal("Catalog row " + chosen.row.line() + ", index "
                    + chosen.animation.index + ". " + e.getMessage());
        }
    }

    private static int[] markers(Path folder, Sheet sheet, int kind, int width, int height)
            throws IOException {
        byte[] bytes = PackFaces.read(folder.resolve(sheet.name + SUFFIX[kind]), MAX_PNG);
        return PackFaces.raster(bytes, width, height);
    }

    private static int marker(int argb) throws IOException {
        int r = (argb >>> 16) & 255;
        int g = (argb >>> 8) & 255;
        int b = argb & 255;
        require((r == 0 || r == 255) && (g == 0 || g == 255) && (b == 0 || b == 255),
                "Unsupported marker color.");
        int channels = (r & 4) | (g & 2) | (b & 1);
        // Additive components can encode overlapping body and hand markers.
        return channels == 0 ? 8 : channels;
    }

    private static void frame(Sheet sheet, int start, int stride, int[] pixels,
            int[] offsets, int[] shadow, ByteBuffer out) throws IOException {
        int x0 = sheet.width, y0 = sheet.height, x1 = -1, y1 = -1;
        int anchorX = -1, anchorY = -1;
        int markers = 0;
        for (int y = 0; y < sheet.height; y++) {
            for (int x = 0; x < sheet.width; x++) {
                int pos = start + stride * y + x;
                if (pixels[pos] != 0) {
                    x0 = Math.min(x0, x);
                    y0 = Math.min(y0, y);
                    x1 = Math.max(x1, x);
                    y1 = Math.max(y1, y);
                }
                if (offsets[pos] != 0) {
                    int bits = marker(offsets[pos]);
                    require((bits & markers) == 0, "Duplicate body marker.");
                    markers |= bits;
                }
                if (shadow[pos] == 0xffffffff) {
                    require(anchorX < 0, "Duplicate shadow anchor.");
                    anchorX = x;
                    anchorY = y;
                }
            }
        }
        require(anchorX >= 0 && (markers & 2) != 0, "Missing shadow or body center.");
        require(x1 >= 0, "Fully transparent frame.");
        out.put((byte) (x1 - x0 + 1)).put((byte) (y1 - y0 + 1))
                .put((byte) (anchorX - x0)).put((byte) (anchorY - y0));
        for (int y = y0; y <= y1; y++) {
            int row = start + y * stride;
            for (int x = x0; x <= x1; x++) out.putInt(pixels[row + x]);
        }
    }
}
