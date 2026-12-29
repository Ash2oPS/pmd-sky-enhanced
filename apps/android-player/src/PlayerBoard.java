package org.skyfoundation.player;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Rect;
import java.nio.CharBuffer;
import java.util.Arrays;

/** The secondary panel owns only presentation state. No menu choice or
 * inventory index is synthesized. Each action goes back through normal input. */
final class PlayerBoard {
    static final int NATIVE = 0, START = 1, MAP = 2, DUNGEON = 3, HELP = 4, PANEL = 5, SQUAD = 6, GUIDE = 7;
    static final int KEY = 1 << 16, SWITCH = 1 << 17;
    private static final int SUN = 0xffd64a, ICE = 0x00e7e7, WHITE = 0xffffff;
    private static final int SIZE = PlayerFrame.PANEL;
    private static final int W = 1240, H = 1080;
    private static final int LIST_W = 184, LIST_H = 128;
    private final PlayerInk ink = new PlayerInk();
    private final Paint paint = new Paint(0);
    private final Rect source = new Rect(), dest = new Rect();
    private final Bitmap panel = bitmap(256, 192);
    private final Bitmap front = bitmap(256, 192);
    private final PlayerDungeon dungeon = new PlayerDungeon();
    private final int[] previous = new int[SIZE];
    private final int[] underList = new int[LIST_W * LIST_H];
    private final char[] text = new char[512];
    private final CharBuffer sentence = CharBuffer.wrap(text);
    private PlayerLayout shown;
    private long epoch = -1;
    private int shownMode, menuAt, detailAt, originX, originY, menuW, menuH, menuScale;
    private boolean menu, previousMenu, openingReady, retiring, listVisible;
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
                    ink.sample(f.panels, 0, x, y, w, h, d[7] == 0 && !f.routed(), true);
                    if (heading(d, p, "CommandesDéplacer")) ink.sampleKeys(f.panels, true);
                    else if (heading(d, p, "CommandesSedéplacer") && d[7] == PlayerFrame.GROUND)
                        ink.sampleKeys(f.panels, false);
                }
            } else {
                bottom++;
                if (d[p + 17] != 0 || d[p + 23] > 0) menu = true;
                if (d[41] == 1 && kind == 1 && w >= 32 && h >= 24) {
                    menuAt = p;
                    ink.sample(f.panels, SIZE, x, y, w, h, d[7] == 0 && !f.routed(), false);
                }
                if (kind == 8) detailAt = p;
            }
        }
        if (d[7] == PlayerFrame.ORIGINAL && !f.routed()) {
            if (d[42] != 0 && d[41] == 1 && bottom == 2 && menuAt >= 0 && detailAt >= 0
                    && d[menuAt + 17] == 1 && d[menuAt + 4] == 8 && d[menuAt + 5] == 8
                    && d[menuAt + 6] <= LIST_W && d[menuAt + 7] <= LIST_H
                    && d[detailAt + 4] == 8 && d[detailAt + 5] == 136
                    && d[detailAt + 6] == 240 && d[detailAt + 7] == 48) return START;
            if (openingReady && epoch == f.epoch && controls && other == 1
                    && d[18] == 1 && d[42] != 0 && d[41] == 0
                    && (bottom == 0 || (bottom == 1 && detailAt >= 0))
                    && sameOpening(f.panels)) {
                menu = true;
                return START;
            }
            return NATIVE;
        }
        // The game is now on the upper surface. Always preserve B on the
        // lower surface unless its entire role has been established.
        if (d[42] == 0) return PANEL;
        if (d[40] == 1) return MAP;
        if (d[7] == PlayerFrame.DUNGEON && d[48] > 0 && d[53] != 0 && d[16] > 0) return SQUAD;
        if (d[18] != 1 || !controls || other != 1) return PANEL;
        // A level-up or story window can temporarily own the map's memory.
        // The current party remains authoritative while B only shows controls.
        if (d[7] == PlayerFrame.DUNGEON && d[16] > 0 && d[53] != 0) return DUNGEON;
        return d[43] == PlayerFrame.DUNGEON ? GUIDE : HELP;
    }

    // The guest retires the list metadata before erasing the actual window.
    // Require the whole scene and help box to match the verified split. The
    // list can either disappear completely or retain its entire border with
    // a live cursor/highlight inside. Never authorize a choice from this.
    private boolean sameOpening(int[] panels) {
        boolean visible = true, erased = true;
        if (!retiring) panel.getPixels(underList, 0, menuW, originX, originY, menuW, menuH);
        for (int i = 0; i < SIZE; ++i) {
            int current = panels[SIZE + i];
            int x = (i & 255) - originX, y = (i >> 8) - originY;
            if (x < 0 || x >= menuW || y < 0 || y >= menuH) {
                if (current != previous[i]) return false;
            } else {
                if (current != underList[y * menuW + x]) erased = false;
                if (current != previous[i] && (x < 8 || x >= menuW - 8 || y < 8 || y >= menuH - 8))
                    visible = false;
                if (!visible && !erased) return false;
            }
        }
        listVisible = !erased;
        return true;
    }

    // Only skip uploads after exact comparisons, never on a weak fingerprint.
    boolean unchanged(PlayerFrame f, int mode, PlayerLayout view) {
        if (shown != view || epoch != f.epoch || shownMode != mode || previousMenu != menu
                || mode == START || mode == NATIVE) return false;
        if ((mode == DUNGEON || mode == SQUAD) && !dungeon.unchanged(f)) return false;
        if (mode == DUNGEON) {
            if (f.data[13] == 1) {
                for (int i = 0; i < f.map.length; i++) if (f.map[i] != previous[i]) return false;
            }
        } else {
            for (int i = 0; i < SIZE; i++) if (f.panels[i] != previous[i]) return false;
        }
        return true;
    }

    void posted(PlayerFrame f, int mode, PlayerLayout view) {
        if (shownMode == START && mode != START) clearOpening();
        shown = view;
        shownMode = mode;
        previousMenu = menu;
        epoch = f.epoch;
        if (mode == DUNGEON || mode == SQUAD) dungeon.posted(f);
        if (mode == START) {
            openingReady = true;
            retiring = menuAt < 0;
            if (!retiring) System.arraycopy(f.panels, SIZE, previous, 0, SIZE);
        } else if (mode == DUNGEON) {
            if (f.data[13] == 1) System.arraycopy(f.map, 0, previous, 0, f.map.length);
        } else if (mode != NATIVE) {
            System.arraycopy(f.panels, 0, previous, 0, SIZE);
        }
    }

    private void clearOpening() {
        openingReady = false;
        retiring = false;
        Arrays.fill(underList, 0);
        Arrays.fill(text, (char) 0);
        sentence.limit(0);
    }

    void clear() {
        clearOpening();
        shown = null;
        epoch = -1;
        shownMode = NATIVE;
        Arrays.fill(previous, 0);
        dungeon.clear();
        panel.eraseColor(0);
        front.eraseColor(0);
        ink.clear();
    }

    void draw(Canvas c, PlayerFrame f, PlayerLayout view, int mode) {
        // The shared bitmaps may change even if Canvas submission fails.
        // Only posted() makes the new split available for a transition.
        openingReady = false;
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
            if (mode == DUNGEON || mode == SQUAD) {
                dungeon.draw(c, f, ink, panel);
                return;
            }
            ink.tile();
            String heading = mode == START ? "Aventure" : mode == MAP ? "Carte du monde"
                    : "Commandes";
            bar(heading, mode == START, mode != GUIDE);
            int y = mode == GUIDE ? 179 : 114;
            ink.box(mode == START, 76, y, 1088, 832, 4);
            if (mode != START || menuAt >= 0)
                panel.setPixels(mode == START ? f.atlas : f.panels, 0, 256, 0, 0, 256, 192);
            blit(c, panel, 0, 0, 256, 192, 108, y + 32, 4);
            if (mode == START) start(c, f);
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

    private void bar(String label, boolean green, boolean buttons) {
        ink.box(green, 60, 8, 1120, 110, 4);
        ink.line(label, 111, 36, 5, SUN);
        ink.line("R3", 839, 40, 4, ICE);
        ink.line("Mode DS", 925, 40, 4, WHITE);
        if (!buttons) return;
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
        if (menuAt >= 0) {
            originX = d[menuAt + 4];
            originY = d[menuAt + 5];
            menuW = d[menuAt + 6];
            menuH = d[menuAt + 7];
            menuScale = Math.min(5, Math.min(990 / menuW, 640 / menuH));
            front.setPixels(f.atlas, SIZE, 256, 0, 0, 256, 192);
            listVisible = true;
            // Only reflow fully recognized, single-color, undecorated text.
            int p = detailAt;
            sentence.limit(d[p + 3] == 1 && d[p + 31] == 0 ? readSentence(d, p) : 0);
        } else if (listVisible) {
            int x = originX + 8, y = originY + 8;
            front.setPixels(f.panels, SIZE + y * 256 + x, 256, x, y, menuW - 16, menuH - 16);
        }
        if (listVisible) blit(c, front, originX, originY, menuW, menuH, 125, 146, menuScale);
        ink.box(true, 125, 785, 990, 123, 3);
        int width = ink.len(sentence);
        if (width > 0 && width <= 460) {
            ink.middle(sentence, 620, 845, Math.min(4, 920 / width), WHITE);
        } else {
            // Live icons, color changes and reveal animations stay native.
            blit(c, front, 16, 144, 224, 32, 284, 798, 3);
        }
    }

    private int readSentence(int[] data, int p) {
        int used = 0, right = 0, topY = -1;
        for (int i = 0; i < data[p + 28]; i++) {
            int g = data[p + 27] + i * PlayerFrame.GLYPH;
            int x = data[g + 1], y = data[g + 2], code = data[g];
            if (used > text.length - 2 || data[g + 6] != 0xffffffff || code < 32 || code > 255
                    || code == 189 || code == 190 || (code >= 127 && code < 161)) return 0;
            if (used != 0 && (topY != y || x - right >= 3)) text[used++] = ' ';
            text[used++] = (char) code;
            right = x + data[g + 3];
            topY = y;
        }
        return used;
    }

    // Half-open regions in the exact coordinate system used by draw().
    int hit(int px, int py) {
        if (shown == null || shownMode == NATIVE || shownMode == PANEL || scale <= 0
                || px < left || py < top) return -1;
        int x = (int) ((px - left) / scale), y = (int) ((py - top) / scale);
        if (y >= 8 && y < 118 && x >= 800 && x < 1180) return SWITCH;
        if (retiring || shownMode == DUNGEON || shownMode == SQUAD || shownMode == GUIDE) return -1;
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
