package org.skyfoundation.player;

import static org.junit.Assert.*;
import static org.skyfoundation.player.PlayerVisuals.*;
import java.awt.image.BufferedImage;
import java.nio.file.Files;
import java.nio.file.Path;
import org.json.JSONArray;
import org.json.JSONObject;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.annotation.Config;
import org.robolectric.annotation.GraphicsMode;

/** Render the real Android view at the approved size. No cartridge or network access. */
@RunWith(RobolectricTestRunner.class)
@Config(manifest = Config.NONE, sdk = 35, qualifiers = "w1240dp-h1080dp-mdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
public final class ZipVisualsPaintCheck {
    private static int[] font() throws Exception {
        // The approved offline design embeds the original local glyph table.
        // Read only that JSON literal, never run scripts from the reference.
        String prefix = "const font=";
        Path page = Path.of(System.getProperty("sky.approved"), "maquette.html");
        String line = Files.readAllLines(page).stream().filter(s -> s.startsWith(prefix))
                .findFirst().orElseThrow();
        JSONObject table = new JSONObject(line.substring(prefix.length(), line.lastIndexOf('}') + 1));
        int[] glyphs = new int[224 * 13];
        for (int c = 32; c <= 255; ++c) {
            JSONArray glyph = table.getJSONArray(Integer.toString(c));
            assertEquals(13, glyph.length());
            for (int j = 0; j < 13; ++j) glyphs[(c - 32) * 13 + j] = glyph.getInt(j);
        }
        return glyphs;
    }

    @Test public void eachApprovedScreen() throws Exception {
        int[] font = font();
        int[] sample = new int[8];
        PlayerOptions options = new PlayerOptions(1, true, true, true, false);
        options.row = PlayerOptions.VISUALS;
        PlayerVisuals art = options.art;
        art.attach(1, (id, command, arg, out, text) -> {
            assertEquals(STATUS, command);
            System.arraycopy(sample, 0, out, 0, out.length);
            return 0;
        });
        OptionsPaintCheck report = new OptionsPaintCheck();
        for (String step : new String[]{"open", "zip", "busy", "done"}) {
            switch (step) {
                case "open":
                    art.press(true);
                    assertEquals(BROWSE, art.row);
                    break;
                case "zip":
                    art.move(1, 0);
                    assertEquals(UPDATE, art.row);
                    assertEquals(PICK, art.press(true));
                    break;
                case "busy":
                    sample[0] = IMPORTING;
                    sample[1] = 64;
                    art.opened(true);
                    assertEquals(TRANSFER, art.page);
                    break;
                case "done":
                    sample[0] = IMPORTED;
                    sample[1] = 100;
                    sample[2] = sample[3] = sample[5] = 1;
                    sample[4] = 2;
                    art.poll();
                    assertEquals(PORTRAITS, art.row);
                    assertTrue(art.fresh);
                    break;
                default: fail(step);
            }
            BufferedImage actual = OptionsPaintCheck.draw(options, font);
            report.save(step, actual);
            report.compare(step, actual);
            if (step.equals("done")) {
                sample[0] = IMPORTED_PARTIAL;
                art.poll();
                assertTrue(art.fresh);
                BufferedImage partial = OptionsPaintCheck.draw(options, font);
                report.save("partial", partial);
                int first = 0, second = 0;
                for (int y = 0; y < 1080; ++y) {
                    for (int x = 0; x < 1240; ++x) {
                        if (actual.getRGB(x, y) == partial.getRGB(x, y)) continue;
                        if (x < 119 || x >= 1140) fail("partial notice outside its panel");
                        if (y >= 738 && y < 803) ++first;
                        else if (y >= 808 && y < 873) ++second;
                        else fail("unexpected change outside the two help lines");
                    }
                }
                assertTrue(first > 0 && second > 0);
                BufferedImage pair = new BufferedImage(2480, 1080, BufferedImage.TYPE_INT_ARGB);
                pair.getRaster().setRect(0, 0, actual.getRaster());
                pair.getRaster().setRect(1240, 0, partial.getRaster());
                report.save("partial-pair", pair);
            }
        }
    }
}
