package org.skyfoundation.player;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.file.Files;
import java.nio.file.LinkOption;
import java.nio.file.Path;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.HexFormat;
import java.util.stream.Stream;
import static org.skyfoundation.player.DisplaysHostCheck.require;

/** Read-only independent check of raw normal generations produced by the driver. */
final class EngineResumeGeneration {
    static final int SIZE = 131072;
    private static final String ONE = "g00000000000000000001";
    private final Path slot;
    private final byte[] original;
    private final String metadata;

    private static void sum(byte[] bytes, int start, int end, boolean allowBlank) {
        ByteBuffer view = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN);
        int expected = view.getInt(start);
        boolean blank = expected == 0 || expected == -1;
        int actual = 0;
        for (int i=start+4; i<end; i+=4) {
            int value = view.getInt(i);
            blank &= value == expected;
            actual += value;
        }
        require(blank ? allowBlank : actual == expected, "native record integrity");
    }

    static void validate(byte[] bytes) {
        require(bytes.length==SIZE, "raw battery length");
        sum(bytes,0,0xb65c,false);
        sum(bytes,0xc800,0x17e5c,false);
        sum(bytes,0x19000,0x1e800,true);
        sum(bytes,0x1ea00,0x1eb00,false);
        require(Arrays.equals(bytes,0,0xb65c,bytes,0xc800,0x17e5c),"normal copies disagree");
    }

    private static String manifest(String image, byte[] raw, String slot) throws Exception {
        MessageDigest hash = MessageDigest.getInstance("SHA-256");
        hash.update("sky-player:1\0C2SP:0\0eeprom:131072\0mods:0\0".getBytes(java.nio.charset.StandardCharsets.US_ASCII));
        byte[] domain = hash.digest(HexFormat.of().parseHex(image));
        StringBuilder values = new StringBuilder();
        for(byte v:domain){
            if(values.length()!=0) values.append(',');
            values.append(v&255);
        }
        return "{\"schema\":1,\"profile\":\"local\",\"slot\":\"" + slot
                + "\",\"context_sha256\":[" + values + "],\"generation\":1,\"format\":\"raw\",\"sha256\":\""
                + HexFormat.of().formatHex(hash.digest(raw)) + "\"}";
    }

    private static byte[] read(Path path, int size) throws Exception {
        require(Files.isRegularFile(path,LinkOption.NOFOLLOW_LINKS) && Files.size(path)==size,
                "missing or unexpected generation file");
        return Files.readAllBytes(path);
    }

    EngineResumeGeneration(Path root, Path reference, String digest) throws Exception {
        Path expected = reference.resolve("target/evidence/qa-slot/profiles/local/saves/normal1").resolve(ONE);
        original = read(expected.resolve("save.sav"),SIZE);
        validate(original);
        String declaration = manifest(digest,original,"normal1");
        require(Files.size(expected.resolve("metadata.json"))==declaration.length()
                && declaration.equals(Files.readString(expected.resolve("metadata.json"))),"reference metadata");
        metadata = manifest(digest,original,"main");
        slot = root.resolve("profiles/local/saves/main");
    }

    String digest() throws Exception {
        return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(original));
    }

    void check(boolean committed) throws Exception {
        Path directory = slot.resolve(ONE);
        if (!committed) {
            require(Files.notExists(directory,LinkOption.NOFOLLOW_LINKS),"premature generation");
            return;
        }
        try(Stream<Path> entries = Files.list(slot)) {
            require(entries.allMatch(p->p.equals(directory)||p.getFileName().toString().equals(".slot.lock")),
                    "unexpected additional generation");
        }
        try(Stream<Path> entries = Files.list(directory)){
            require(entries.count()==2,"unexpected generation contents");
        }
        byte[] actual = read(directory.resolve("save.sav"),SIZE);
        validate(actual);
        require(Arrays.equals(original,actual),"generation differs from Windows reference");
        Path file=directory.resolve("metadata.json");
        require(Files.size(file)==metadata.length()&&metadata.equals(Files.readString(file)),"slot identity");
    }
}
