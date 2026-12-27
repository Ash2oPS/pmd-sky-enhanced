package org.skyfoundation.player;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Rect;
import java.util.Arrays;

/** The lower dungeon surface. Party data and art always come from the same
 * publication. Never recover names or terrain from unseen game state. */
final class PlayerDungeon {
    private static final int SUN = 0xffd64a, ICE = 0x00e7e7, WHITE = 0xffffff;
    private static final int PAPER = 0x212121;
    private final Paint paint = new Paint(0);
    private final Rect src = new Rect(), dest = new Rect();
    private final PlayerMap cartography = new PlayerMap();
    private final Bitmap map = bitmap(PlayerMap.WIDTH, PlayerMap.HEIGHT);
    private final Bitmap room = bitmap(1240, 360);
    private final Bitmap faces = bitmap(40, 160);
    private final int[] blocks = new int[1240 * 24];
    private final int[] shown = new int[64];
    private final String[] health = new String[4], level = new String[4];
    private final int[] lastHealth = new int[4], lastLevel = new int[4];
    private String floorLabel;
    private int floor, revision;
    private long epoch = -1;

    PlayerDungeon() {
        paint.setFilterBitmap(false);
        paint.setAntiAlias(false);
    }

    private static Bitmap bitmap(int width, int height) {
        Bitmap b = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888);
        b.setDensity(Bitmap.DENSITY_NONE);
        return b;
    }

    void clear() {
        epoch = -1;
        revision = 0;
        floor = 0;
        Arrays.fill(blocks, 0);
        Arrays.fill(shown, 0);
        cartography.clear();
        map.eraseColor(0);
        room.eraseColor(0);
        faces.eraseColor(0);
    }

    boolean unchanged(PlayerFrame frame) {
        int[] d = frame.data;
        if (d[13] != shown[13] || d[16] != shown[16] || d[59] != shown[59]) return false;
        for (int i = 20; i < 40; ++i) if (d[i] != shown[i]) return false;
        for (int i = 48; i <= 57; ++i) if (i != 53 && d[i] != shown[i]) return false;
        return d[48] > 0 || (d[14] == shown[14] && d[15] == shown[15]);
    }

    void posted(PlayerFrame f) {
        System.arraycopy(f.data, 0, shown, 0, shown.length);
    }

    private void fill(Canvas c, int x, int y, int w, int h, int color) {
        paint.setColor(color | 0xff000000);
        c.drawRect(x, y, x + w, y + h, paint);
    }

    private void blit(Canvas c, Bitmap image, int u, int v, int width, int height,
                      int x, int y, int zoom) {
        src.set(u, v, u + width, v + height);
        dest.set(x, y, x + width * zoom, y + height * zoom);
        paint.setAlpha(255);
        c.drawBitmap(image, src, dest, paint);
    }

    // Precompose the nine translucent areas only on a theme change. The
    // display then submits one opaque texture, even on a blinking map.
    private static int tint(int pixel, int rgb, int opacity) {
        int result = 0xff000000;
        for (int shift = 0; shift <= 16; shift += 8) {
            int src = (rgb >> shift) & 255, dst = (pixel >> shift) & 255;
            int value = (src * opacity + 127) / 255 + (dst * (255-opacity) + 127) / 255;
            result |= value << shift;
        }
        return result;
    }

    private static int[] shades() {
        int[] values = new int[8 * 256];
        for (int v = 0; v < 256; v++) {
            int base = tint(v * 0x010101, 0x0a1228, 44);
            values[v] = base;
            for (int i = 0; i < 7; ++i) {
                base = tint(base, 0x070a23, 16+i);
                values[(i+1) * 256 + v] = base;
            }
        }
        return values;
    }

    private static final int[] SHADES = shades();

    private void updateRoom(int[] d) {
        int at = d[58];
        for (int v = 0; v < 360; v += 24) {
            for (int x = 0; x < 1240; ++x) {
                int col = (x + 28) / 3;
                int edge = Math.min(x, 1239 - x);
                int bias = edge < 30 ? 0 : 256 * Math.min(7, 1 + (edge - 30) / 4);
                for (int j = 0; j < 24; ++j) {
                    int y = v + 12 + j;
                    int tile = d[at + (y / 24) * 18 + col / 24];
                    int p = d[at + 288 + tile * 576 + (y % 24) * 24 + col % 24];
                    blocks[j*1240+x] = (SHADES[bias + (p >> 16 & 255)] & 0xffff0000)
                            | (SHADES[bias + (p >> 8 & 255)] & 0x00ff00)
                            | (SHADES[bias + (p & 255)] & 255);
                }
            }
            room.setPixels(blocks, 0, 1240, 0, v, 1240, 24);
        }
    }

    private void background(Canvas c, PlayerFrame f, PlayerInk ink) {
        if (f.data[58] == 0) {
            ink.tile();
            revision = 0;
            return;
        }
        if (epoch != f.epoch || revision != f.data[59]) {
            updateRoom(f.data);
            revision = f.data[59];
            epoch = f.epoch;
        }
        src.set(0, 0, 1240, 360);
        dest.set(0, 0, 1240, 1080);
        paint.setAlpha(255);
        c.drawBitmap(room, src, dest, paint);
    }

    void draw(Canvas c, PlayerFrame f, PlayerInk ink, Bitmap panel) {
        int[] d = f.data;
        boolean secondary = d[48] != 0;
        int count = 0;
        for (int i = 0; i < 4; ++i) {
            if (secondary ? d[49+i] >= 0 : d[20+5*i] != 0) ++count;
        }
        if (secondary) {
            ink.sample(f.panels, 0, 24, 128, 208, 64, false, false);
            panel.setPixels(f.panels, 0, 256, 0, 0, 256, 192);
        }
        background(c, f, ink);
        if (floor != d[16]) {
            floor = d[16];
            floorLabel = "Étage " + floor;
        }
        ink.box(false, 60, 8, 1120, 110, 4);
        ink.line("En donjon", 111, 36, 5, SUN);
        ink.middle(floorLabel, 613, 65, Math.min(5, 335 / Math.max(1, ink.len(floorLabel))), WHITE);
        ink.line("R3", 839, 40, 4, ICE);
        ink.line("Mode DS", 925, 40, 4, WHITE);
        int height = count > 2 ? 410 : 652;
        ink.box(false, 60, 114, 1120, height + 64, 4);
        if (cartography.update(f, secondary, height)) {
            map.setPixels(cartography.pixels, 0, PlayerMap.WIDTH, 0, 0, PlayerMap.WIDTH, height);
        }
        blit(c, map, 0, 0, PlayerMap.WIDTH, height, 92, 146, 1);
        faces.setPixels(d, d[53], 40, 0, 0, 40, 160);
        int rank = 0;
        for (int row = 0; row < 4; ++row) {
            int slot = secondary ? d[49+row] : row;
            if (slot < 0 || d[20+5*slot] == 0) continue;
            int x = (count % 2 == 1 && rank == count-1) ? 344 : 60 + (rank % 2) * 568;
            int y = 178 + height + (rank / 2) * 242;
            member(c, ink, panel, f, row, slot, x, y);
            rank++;
        }
    }

    private void member(Canvas c, PlayerInk ink, Bitmap panel, PlayerFrame f,
                        int row, int slot, int x, int y) {
        int[] d = f.data;
        int p = 20 + 5 * slot;
        int hp = d[p + 3], max = d[p + 4];
        boolean leader = d[p + 1] == 1;
        if (lastHealth[slot] != (hp << 16 | max) || health[slot] == null) {
            health[slot] = hp + "/" + max;
            lastHealth[slot] = hp << 16 | max;
        }
        if (lastLevel[slot] != d[p + 2] || level[slot] == null) {
            level[slot] = "N." + d[p + 2];
            lastLevel[slot] = d[p + 2];
        }
        ink.box(false, x, y, 552, 242, 4);
        boolean face = d[54+slot] != 0;
        int begin = face ? 220 : 46;
        if (face) {
            fill(c, x+36, y+37, 168, 168, leader ? 0xffcf54 : 0x859cc6);
            fill(c, x+40, y+41, 160, 160, PAPER);
            blit(c, faces, 0, 40*slot, 40, 40, x+40, y+41, 4);
        }
        int tx = x + 508 - ink.len(level[slot]) * 4;
        int available = tx - x - begin - 24;
        if (d[48] != 0) {
            int r = 136 + 12 * row;
            int span = 1;
            for (int u = 32; u < 100; ++u) {
                for (int v = r; v < r + 12; ++v) {
                    int color = f.panels[u + v * 256] & 0xffffff;
                    if (color != PAPER && color != 0x080808 && color != 0) span = u - 31;
                }
            }
            int scale = Math.max(1, Math.min(5, available / span));
            blit(c, panel, 32, r, span, 12, x+begin, y+66-6*scale, scale);
        } else {
            String name = leader ? "Meneur" : (slot == 1 ? "Partenaire" : "Allié");
            int scale = Math.max(1, Math.min(5, available / Math.max(1, ink.len(name))));
            ink.line(name, x+begin, y+66-6*scale, scale, leader ? SUN : ICE);
        }
        ink.line(level[slot], tx, y+43, 4, WHITE);
        int len = Math.max(1, ink.len(health[slot]));
        int scale = Math.max(1, Math.min(5, (421 - begin) / len));
        boolean danger = hp * 4 <= max;
        ink.line("PV", x+begin, y+111, 4, WHITE);
        ink.line(health[slot], x+508-len*scale, y+133-6*scale, scale, danger ? 0xff8a75 : WHITE);
        int width = 512 - begin;
        int length = max <= 0 ? 0 : Math.min(width, (width * hp + max - 1) / max);
        fill(c, x+begin-4, y+165, width+8, 36, 0x080808);
        fill(c, x+begin, y+169, width, 28, 0x505568);
        fill(c, x+begin, y+169, length, 28, danger ? 0xe7373e : 0x29b64c);
        fill(c, x+begin, y+169, length, 9, danger ? 0xffa493 : 0x9cffad);
        fill(c, x+begin, y+193, length, 4, danger ? 0xa92934 : 0x218031);
    }
}
