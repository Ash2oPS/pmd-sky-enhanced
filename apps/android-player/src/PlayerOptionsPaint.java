package org.skyfoundation.player;

import android.graphics.Canvas;
import android.graphics.Paint;

/** Lower-screen menu in the same 1240 x 1080 coordinates as PlayerBoard. */
final class PlayerOptionsPaint {
    private static final int SUN = 0xffd64a, ICE = 0x00e7e7, WHITE = 0xffffff;
    private static final String[] LABELS = {"Profil audio", "Affichage", "Fluidité", "Relief 3D",
            "Rythme en donjon"};
    private static final String[] AUDIO = {"Original", "Enhanced", "Enhanced+"};
    private static final String[][] HELP = {
        {"Le son d'origine de la DS.", "Les instruments ne sont pas lissés."},
        {"Les instruments sont lissés.", "Le son reste proche de l'original."},
        {"La stéréo est plus large.", "Les aigus sont plus doux."},
        {"Retrouve les écrans de la DS.", "La disposition d'origine est gardée."},
        {"Les menus et les décors s'adaptent", "à la taille des écrans."},
        {"Affichage à 60 Hz.", "La vitesse du jeu reste la même."},
        {"Affichage jusqu'à 120 Hz.", "Les mouvements sont plus fluides."},
        {"Le relief demande le mode adaptatif.", "Change l'affichage pour l'activer."},
        {"Les décors restent en 2D.", "Les dessins d'origine sont conservés."},
        {"Les lieux et les donjons prennent", "du relief en perspective légère."},
        {"Tes alliés et tes ennemis agissent", "après chacune de tes actions."},
        {"Tes alliés et tes ennemis agissent", "même si tu restes sur place."}
    };

    private final PlayerInk ink = new PlayerInk();
    private final Paint fill = new Paint(0);
    private final Paint fallback = new Paint(Paint.ANTI_ALIAS_FLAG);

    void draw(Canvas canvas, int[] font, PlayerOptions options) {
        int row = options.row;
        ink.begin(canvas, font);
        try {
            ink.tile();
            panel(16, 112);
            text(canvas, font, "Options Enhanced", 113, 38, 6, SUN, false);
            text(canvas, font, "En pause", 992, 45, 5, ICE, true);
            panel(154, 518);
            for (int i = 0; i < LABELS.length; ++i) {
                int y = PlayerOptions.TOP + 16 + i * PlayerOptions.ROW_HEIGHT;
                boolean selected = row == i;
                boolean unavailable = i == 3 && !options.adaptive;
                if (selected) {
                    fill.setColor(0xff323d64);
                    canvas.drawRect(96, y - 12, 1144, y + 70, fill);
                    arrow(canvas, 161, y + 28, -1, SUN);
                }
                text(canvas, font, LABELS[i], 192, y, 5, selected ? SUN : WHITE, false);
                if (!unavailable) {
                    int color = selected ? SUN : 0x878dac;
                    arrow(canvas, 699, y + 28, 1, color);
                    arrow(canvas, 1125, y + 28, -1, color);
                }
                String value;
                switch (i) {
                    case 0: value = AUDIO[options.audio]; break;
                    case 1: value = options.adaptive ? "Adaptatif" : "DS"; break;
                    case 2: value = options.smooth ? "120 Hz" : "60 Hz"; break;
                    case 3: value = unavailable ? "Indisponible" : options.depth ? "Oui" : "Non"; break;
                    case PlayerOptions.RHYTHM: value = options.realtime ? "Temps réel" : "Tour par tour"; break;
                    default: throw new AssertionError();
                }
                text(canvas, font, value, 914, y, 5, unavailable ? 0xa9a9ae : ICE, true);
            }
            panel(696, 206);
            int help;
            switch (row) {
                case 0: help = options.audio; break;
                case 1: help = options.adaptive ? 4 : 3; break;
                case 2: help = options.smooth ? 6 : 5; break;
                case 3: help = !options.adaptive ? 7 : options.depth ? 9 : 8; break;
                case PlayerOptions.RHYTHM: help = options.realtime ? 11 : 10; break;
                default: throw new AssertionError();
            }
            text(canvas, font, HELP[help][0], 119, 738, 5, WHITE, false);
            text(canvas, font, HELP[help][1], 119, 808, 5, WHITE, false);
            panel(928, 124);
            text(canvas, font, "A", 164, 960, 5, ICE, false);
            text(canvas, font, "Appliquer", 221, 960, 5, WHITE, false);
            text(canvas, font, "B", 740, 960, 5, ICE, false);
            text(canvas, font, "Annuler", 797, 960, 5, WHITE, false);
        } finally {
            ink.end();
        }
    }

    private void panel(int y, int height) {
        // The nine-slice includes two transparent rows above and below.
        ink.box(false, 60, y - 8, 1120, height + 16, 4);
    }

    private void arrow(Canvas canvas, int x, int y, int direction, int color) {
        for (int i = 0; i < 6; ++i) {
            int left = x + direction * 5 * i;
            fill.setColor(0xff080808);
            canvas.drawRect(left, y - 5 * i, left + 5, y + 5 * i + 5, fill);
            fill.setColor(0xff000000 | color);
            canvas.drawRect(left, y - 5 * i - 4, left + 5, y + 5 * i + 1, fill);
        }
    }

    private void text(Canvas canvas, int[] font, String value, int x, int y,
                      int scale, int color, boolean center) {
        if (font != null && font.length >= 224 * 13 && font[('A' - 32) * 13] > 0) {
            if (center) x -= ink.len(value) * scale / 2;
            ink.line(value, x, y, scale, color, 0);
            return;
        }
        // The game can still be loading, or the native layout can omit the font.
        fallback.setTextSize(9 * scale);
        fallback.setColor(0xff000000 | color);
        fallback.setTextAlign(center ? Paint.Align.CENTER : Paint.Align.LEFT);
        canvas.drawText(value, x, y + 9 * scale, fallback);
    }
}
