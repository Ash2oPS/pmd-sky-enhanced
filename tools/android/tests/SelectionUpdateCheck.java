package org.skyfoundation.player;

import static org.junit.Assert.*;
import static org.robolectric.util.ReflectionHelpers.setField;

import java.io.ByteArrayInputStream;
import java.io.File;
import java.io.IOException;
import java.nio.file.Files;
import org.json.JSONArray;
import org.json.JSONObject;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.annotation.Config;

/** No network, APK, device or installation. Bytes are the SHA-256 test vector "abc". */
@RunWith(RobolectricTestRunner.class)
@Config(manifest = Config.NONE, sdk = 35)
public final class SelectionUpdateCheck {
    private static final String REPO = "example/game";
    private static final String DIGEST =
            "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    private static JSONObject data() throws Exception {
        JSONArray assets = new JSONArray();
        for (String file : new String[]{"sky-player.apk", "sky-desktop.exe"})
            assets.put(new JSONObject().put("name", file).put("size", 3)
                    .put("state", "uploaded").put("digest", DIGEST));
        return new JSONObject().put("assets", assets).put("draft", false)
                .put("prerelease", false).put("tag_name", "v0.1.1")
                .put("body", "Sauvegarde automatique en donjon.\r\nReprise au début de l'étage.\nSuite");
    }

    private static PlayerRelease parse(JSONObject data) throws Exception {
        return PlayerRelease.parse(REPO, "0.1.0", data);
    }

    static void offer(PlayerActivity owner) throws Exception {
        setField(owner.updates, "current", "0.1.0");
        setField(owner.updates, "release", parse(data()));
        setField(owner.updates, "phase", PlayerUpdates.Phase.AVAILABLE);
        owner.updateChanged();
    }

    @Test public void stableAndStrictlyNewer() throws Exception {
        assertTrue(PlayerRelease.newer("0.10.0", "0.9.9"));
        assertTrue(PlayerRelease.newer("1.0.0", "0.99.99"));
        for (String tag : new String[]{"main", "v0.1.0", "v0.1.1-rc.1", "v0.0.99", "v0.1.02",
                "v0.1.1+commit", "0.1.1", "v1.1.9999999999"})
            assertNull(parse(data().put("tag_name", tag)));
        assertNull(parse(data().put("draft", true)));
        assertNull(parse(data().put("prerelease", true)));
        PlayerRelease release = parse(data());
        assertEquals("0.1.1", release.version);
        assertEquals("Reprise au début de l'étage.", release.second);
        assertEquals("https://github.com/example/game/releases/download/v0.1.1/sky-player.apk",
                release.address);
    }

    @Test public void requireBothUploads() throws Exception {
        JSONObject doc = data();
        JSONArray files = doc.getJSONArray("assets");
        files.getJSONObject(1).put("state", "open");
        assertNull(parse(doc));
        files.remove(1);
        assertNull(parse(doc));
        doc = data();
        doc.getJSONArray("assets").getJSONObject(0).put("digest", "sha256:abc");
        assertNull(parse(doc));
        doc = data();
        doc.getJSONArray("assets").getJSONObject(0).put("size", -1);
        assertNull(parse(doc));
    }

    @Test public void boundedNotes() throws Exception {
        PlayerRelease r = parse(data().put("body", "a".repeat(90) + "\r\nA\u0000B"));
        assertEquals(80, r.first.length());
        assertEquals("AB", r.second);
    }

    @Test public void partialResumeAndCorruption() throws Exception {
        PlayerRelease r = parse(data());
        File file = File.createTempFile("update", ".test");
        try {
            Files.write(file.toPath(), new byte[]{97});
            byte[] tail = {98, 99};
            assertFalse(r.copy(file, new ByteArrayInputStream(tail), 1, ignored -> false));
            assertEquals(1, file.length());
            assertTrue(r.copy(file, new ByteArrayInputStream(tail), 1, ignored -> true));
            assertTrue(r.matches(file));
            Files.write(file.toPath(), new byte[]{97, 98, 100});
            assertFalse(r.matches(file));
            assertThrows(IOException.class, () -> r.copy(file,
                    new ByteArrayInputStream(new byte[4]), 0, ignored -> true));
            assertThrows(IOException.class, () -> r.copy(file,
                    new ByteArrayInputStream(new byte[2]), 0, ignored -> true));
            assertFalse(r.matches(file));
        } finally { Files.deleteIfExists(file.toPath()); }
    }
}
