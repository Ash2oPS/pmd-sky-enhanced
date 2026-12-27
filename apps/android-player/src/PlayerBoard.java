package org.skyfoundation.player;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Rect;
import java.util.Arrays;

/** The secondary panel owns only presentation state. No menu choice or
 * inventory index is synthesized. Each action goes back through normal input. */
final class PlayerBoard {
    static final int NATIVE = 0, START = 1, MAP = 2, DUNGEON = 3, HELP = 4, PANEL = 5;
    static final int KEY = 1 << 16, SWITCH = 1 << 17;
    private static final int SUN = 0xffd64a, ICE = 0x00e7e7, WHITE = 0xffffff;
    private static final int SIZE = PlayerFrame.PANEL;
    private static final int W = 1240, H = 1080;
    private final PlayerInk ink = new PlayerInk();
    private final Paint paint = new Paint(0);
    private final Rect source = new Rect(), dest = new Rect();
    private final Bitmap panel = bitmap(256, 192);
    private final Bitmap front = bitmap(256, 192);
    private final Bitmap map = bitmap(224, 128);
    private final int[] mapColors = new int[224 * 128];
    private final int[] previous = new int[SIZE];
    private final int[] team = new int[26];
    private final char[] text = new char[512];
    private PlayerLayout shown;
    private long epoch = -1;
    private int shownMode, menuAt, detailAt, originX, originY, menuW, menuH, menuScale;
    private boolean menu, previousMenu;
    private float scale, left, top;

    PlayerBoard() {
        // The default bitmap filter changed with platform API levels.
        paint.setFilterBitmap(false);
        paint.setAntiAlias(false);
    }

    private static Bitmap bitmap(int width, int height) {
        Bitmap b = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888);
        b.setDensity(Bitmap.DENSITY_NONE);
        return b;
    }

    private static boolean heading(int[] d, int at, String title) {
        if (d[at + 3] != 1 || d[at + 28] < title.length()) return false;
        int offset = d[at + 27];
        for (int i = 0; i < title.length(); i++) {
            if (d[offset + i * PlayerFrame.GLYPH] != title.charAt(i)) return false;
        }
        return true;
    }

    int select(PlayerFrame f, boolean enabled) {
        if (!enabled) return NATIVE;
        int[] d = f.data;
        menuAt = detailAt = -1;
        menu = false;
        int bottom = 0, other = 0;
        boolean controls = false;
        for (int i = 0; i < d[19]; i++) {
            int p = PlayerFrame.HEADER + i * PlayerFrame.WINDOW;
            int x = d[p + 4], y = d[p + 5], w = d[p + 6], h = d[p + 7];
            int kind = d[p + 2];
            if (d[p + 1] != 0) {
                other++;
                boolean help = kind == 12 || (kind == 10 && heading(d, p, "Commandes"));
                controls |= help;
                if (help) {
                    ink.sample(f.panels, 0, x, y, w, h, d[7] == 0, true);
                    if (heading(d, p, "CommandesDéplacer")) ink.sampleKeys(f.panels, true);
                    else if (heading(d, p, "CommandesSedéplacer") && d[7] == PlayerFrame.GROUND)
                        ink.sampleKeys(f.panels, false);
                }
            } else {
                bottom++;
                if (d[p + 17] != 0 || d[p + 23] > 0) menu = true;
                if (d[41] == 1 && kind == 1 && w >= 32 && h >= 24) {
                    menuAt = p;
                    ink.sample(f.panels, SIZE, x, y, w, h, d[7] == 0, false);
                }
                if (kind == 8) detailAt = p;
            }
        }
        if (d[7] == PlayerFrame.ORIGINAL) {
            if (d[42] != 0 && d[41] == 1 && bottom == 2 && menuAt >= 0 && detailAt >= 0
                    && d[menuAt + 17] == 1 && d[menuAt + 4] == 8 && d[menuAt + 5] == 8
                    && d[menuAt + 6] <= 184 && d[menuAt + 7] <= 128
                    && d[detailAt + 4] == 8 && d[detailAt + 5] == 136
                    && d[detailAt + 6] == 240 && d[detailAt + 7] == 48) return START;
            return NATIVE;
        }
        // The game is now on the upper surface. Always preserve B on the
        // lower surface unless its entire role has been established.
        if (d[42] == 0) return PANEL;
        if (d[40] == 1) return MAP;
        if (d[18] != 1 || !controls || other != 1) return PANEL;
        if (d[7] == PlayerFrame.DUNGEON && d[13] == 1 && d[16] > 0) return DUNGEON;
        return HELP;
    }

    // Only skip uploads after exact comparisons, never on a weak fingerprint.
    boolean unchanged(PlayerFrame f, int mode, PlayerLayout view) {
        if (shown != view || epoch != f.epoch || shownMode != mode || previousMenu != menu
                || mode == START || mode == NATIVE) return false;
        if (mode == DUNGEON) {
            for (int i = 0; i < team.length; i++) if (f.data[i + 14] != team[i]) return false;
            for (int i = 0; i < f.map.length; i++) if (f.map[i] != previous[i]) return false;
        } else {
            for (int i = 0; i < SIZE; i++) if (f.panels[i] != previous[i]) return false;
        }
        return true;
    }

    void posted(PlayerFrame f, int mode, PlayerLayout view) {
        shown = view;
        shownMode = mode;
        previousMenu = menu;
        epoch = f.epoch;
        if (mode == DUNGEON) {
            System.arraycopy(f.data, 14, team, 0, team.length);
            System.arraycopy(f.map, 0, previous, 0, f.map.length);
        } else if (mode != NATIVE && mode != START) {
            System.arraycopy(f.panels, 0, previous, 0, SIZE);
        }
    }

    void clear() {
        shown = null;
        epoch = -1;
        shownMode = NATIVE;
        Arrays.fill(previous, 0);
        Arrays.fill(mapColors, 0);
        panel.eraseColor(0);
        front.eraseColor(0);
        map.eraseColor(0);
        ink.clear();
    }

    void draw(Canvas c, PlayerFrame f, PlayerLayout view, int mode) {
        int saved = c.save();
        scale = Math.min((float) view.surfaceWidth / W, (float) view.surfaceHeight / H);
        left = (view.surfaceWidth - scale * W) / 2;
        top = (view.surfaceHeight - scale * H) / 2;
        c.translate(left, top);
        c.scale(scale, scale);
        ink.begin(c, f.font);
        try {
            if (mode == PANEL) {
                panel.setPixels(f.panels, 0, 256, 0, 0, 256, 192);
                blit(c, panel, 0, 0, 256, 192, 108, 156, 4);
                return;
            }
            ink.tile();
            String heading = mode == START ? "Aventure" : mode == MAP ? "Carte du monde"
                    : mode == DUNGEON ? "En donjon" : "Commandes";
            bar(heading, mode == START);
            if (mode == DUNGEON) dungeon(c, f);
            else {
                ink.box(mode == START, 76, 114, 1088, 832, 4);
                panel.setPixels(mode == START ? f.atlas : f.panels, 0, 256, 0, 0, 256, 192);
                blit(c, panel, 0, 0, 256, 192, 108, 146, 4);
                if (mode == START) start(c, f);
            }
        } finally {
            ink.end();
            c.restoreToCount(saved);
        }
    }

    private void blit(Canvas c, Bitmap b, int u, int v, int width, int height,
                      int x, int y, int zoom) {
        source.set(u, v, u + width, v + height);
        dest.set(x, y, x + width * zoom, y + height * zoom);
        c.drawBitmap(b, source, dest, paint);
    }

    private void bar(String label, boolean green) {
        ink.box(green, 60, 8, 1120, 110, 4);
        ink.line(label, 111, 36, 5, SUN);
        ink.line("R3", 839, 40, 4, ICE);
        ink.line("Mode DS", 925, 40, 4, WHITE);
        for (int i = 0; i < 3; i++) {
            int x = 60 + i * 378;
            String name = i == 0 ? "Retour" : i == 1 ? "Menu" : menu ? "Valider" : "Action";
            ink.box(green, x, 941, 364, 130, 4);
            int k = x + (364 - 80 - ink.len(name) * 5) / 2;
            ink.icon(i, k, 977, 5);
            ink.line(name, k + 80, 976, 5, WHITE);
        }
    }

    private void start(Canvas c, PlayerFrame f) {
        int[] d = f.data;
        originX = d[menuAt + 4];
        originY = d[menuAt + 5];
        menuW = d[menuAt + 6];
        menuH = d[menuAt + 7];
        menuScale = Math.min(5, Math.min(990 / menuW, 640 / menuH));
        front.setPixels(f.atlas, SIZE, 256, 0, 0, 256, 192);
        blit(c, front, originX, originY, menuW, menuH, 125, 146, menuScale);
        ink.box(true, 125, 785, 990, 123, 3);
        // Only reflow fully recognized, single-color, undecorated text. Keep
        // live icons, color changes and reveal animations in their native form.
        int p = detailAt;
        if (d[p + 3] == 1 && d[p + 28] > 0 && d[p + 31] == 0) {
            String sentence = sentence(d, p);
            if (sentence != null) {
                int width = ink.len(sentence);
                if (width > 0 && width <= 460) {
                    ink.middle(sentence, 620, 845, Math.min(4, 920 / width), WHITE);
                    return;
                }
            }
        }
        blit(c, front, 16, 144, 224, 32, 284, 798, 3);
    }

    private String sentence(int[] data, int p) {
        int used = 0, right = 0, topY = -1;
        for (int i = 0; i < data[p + 28]; i++) {
            int g = data[p + 27] + i * PlayerFrame.GLYPH;
            int x = data[g + 1], y = data[g + 2], code = data[g];
            if (used > text.length - 2 || data[g + 6] != 0xffffffff || code < 32 || code > 255
                    || code == 189 || code == 190 || (code >= 127 && code < 161)) return null;
            if (used != 0 && (topY != y || x - right >= 3)) text[used++] = ' ';
            text[used++] = (char) code;
            right = x + data[g + 3];
            topY = y;
        }
        String result = new String(text, 0, used);
        Arrays.fill(text, 0, used, (char) 0);
        return result;
    }

    private void fill(Canvas c, int x, int y, int w, int h, int color) {
        paint.setColor(color | 0xff000000);
        c.drawRect(x, y, x + w, y + h, paint);
    }

    private final String[] health = new String[4], level = new String[4];
    private final int[] lastHealth = new int[4], lastLevel = new int[4];
    private String floorLabel;
    private int floor;

    private void dungeon(Canvas c, PlayerFrame f) {
        int[] d = f.data;
        ink.box(false, 60, 114, 1120, 565, 4);
        if (floor != d[16]) {
            floor = d[16];
            floorLabel = "Étage " + floor;
        }
        ink.line(floorLabel, 119, 169, 5, SUN);
        ink.line("Équipe", 120, 277, 4, WHITE);
        fill(c, 120, 356, 16, 16, 0xffe700);
        ink.line("Meneur", 151, 340, 4, WHITE);
        fill(c, 120, 415, 16, 16, ICE);
        ink.line("Allié", 151, 399, 4, WHITE);
        for (int i = 0; i < f.map.length; i++) {
            int v = f.map[i];
            mapColors[i] = v == 0xff0000ff ? 0xff638cff : v;
        }
        map.setPixels(mapColors, 0, 224, 0, 0, 224, 128);
        blit(c, map, 0, 0, 224, 128, 425, 191, 3);
        int mx = d[14], my = d[15];
        if (mx >= 2 && my >= 2 && mx <= 222 && my <= 126) {
            int x = 425 + mx * 3, y = 191 + my * 3;
            fill(c, x - 3, y - 6, 6, 12, 0xffe700);
            fill(c, x - 6, y - 3, 12, 6, 0xffe700);
        }
        int count = 0;
        for (int i = 0; i < 4; i++) if (d[20 + i * 5] != 0) count++;
        int slot = 0;
        for (int i = 0; i < 4; i++) {
            int p = 20 + i * 5;
            if (d[p] == 0) continue;
            boolean leader = d[p + 1] == 1;
            int hp = d[p + 3], max = d[p + 4];
            if (lastHealth[i] != hp * 1024 + max) {
                health[i] = hp + "/" + max;
                lastHealth[i] = hp * 1024 + max;
            }
            if (lastLevel[i] != d[p + 2]) {
                level[i] = "Niv. " + d[p + 2];
                lastLevel[i] = d[p + 2];
            }
            int x = count == 1 ? 344 : 60 + (slot % 2) * 568;
            int y = 679 + (slot / 2) * 128;
            boolean compact = count > 2;
            ink.box(false, x, y, 552, compact ? 128 : 256, compact ? 3 : 4);
            String name = leader ? "Meneur" : (slot == 1 ? "Partenaire" : "Allié");
            int size = Math.min(compact ? 3 : 5, 270 / ink.len(name));
            ink.line(name, x + 53, y + (compact ? 21 : 44), size, leader ? SUN : ICE);
            ink.line(level[i], x + 348, y + (compact ? 21 : 52), compact ? 3 : 4, WHITE);
            int base = y + (compact ? 67 : 124);
            ink.line("PV", x + 53, base, compact ? 3 : 5, WHITE);
            int barY = base + (compact ? 4 : 15);
            fill(c, x + 128, barY, 195, 32, 0x080808);
            int length = max <= 0 ? 0 : Math.min(191, (191 * hp + max - 1) / max);
            fill(c, x + 130, barY + 2, length, 27, hp * 4 <= max ? 0xff4239 : 0x39bd39);
            fill(c, x + 130, barY + 2, length, 10, hp * 4 <= max ? 0xff9c84 : 0x9cffad);
            int font = Math.min(compact ? 3 : 5, 164 / ink.len(health[i]));
            ink.line(health[i], x + 345, base, font, WHITE);
            slot++;
        }
    }

    // Half-open regions in the exact coordinate system used by draw().
    int hit(int px, int py) {
        if (shown == null || shownMode == NATIVE || shownMode == PANEL || scale <= 0
                || px < left || py < top) return -1;
        int x = (int) ((px - left) / scale), y = (int) ((py - top) / scale);
        if (y >= 8 && y < 118 && x >= 800 && x < 1180) return SWITCH;
        if (y >= 941 && y < 1071 && x >= 60) {
            int i = (x - 60) / 378;
            if (i < 3 && (x - 60) % 378 < 364) return KEY | (i == 0 ? 2 : i == 1 ? 1024 : 1);
        }
        if (shownMode == START && x >= 125 && y >= 146
                && x < 125 + menuW * menuScale && y < 146 + menuH * menuScale) {
            return (originX + (x - 125) / menuScale) | ((originY + (y - 146) / menuScale) << 8);
        }
        return -1;
    }
}
