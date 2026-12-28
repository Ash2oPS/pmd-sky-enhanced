package org.skyfoundation.player;

import android.graphics.Canvas;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RadialGradient;
import android.graphics.Shader;
import android.graphics.Typeface;

/** Cartridge selection, in the caller's 960 x 540 logical coordinate system. */
final class ImportPaint {
    private static final int GOLD = 0xffFFDA67;
    private static final int LIGHT = 0xffF5FBFF;
    private static final int BODY = 0xffC4D6E8;
    private static final String[] TITLES = {
        "Ouvrir mon jeu", "Copie du jeu", "Fichier incompatible",
        "Copie impossible", "Import indisponible"
    };
    private static final String[] NOTES = {
        "Choisis ton fichier .nds de 128 Mio.",
        "Le fichier est copié sur cet appareil.",
        "Choisis un fichier .nds européen de 128 Mio.",
        "Vérifie l’accès au fichier et l’espace libre.",
        "L’emplacement du jeu est déjà occupé."
    };
    // Keep the approved line spans with the system sans-serif on each device.
    private static final float[] TITLE_WIDTH = {298.5f, 251.75f, 408, 347.5f, 389};
    private static final float[] NOTE_WIDTH = {312, 315.5f, 397.5f, 360, 348};
    private final Paint brush = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.SUBPIXEL_TEXT_FLAG);
    private final Path ray = new Path();
    private final Shader sky = new LinearGradient(0, 0, 950, 530,
            new int[]{0xff1A3653, 0xff111D36, 0xff10182B},
            new float[]{0, .64f, 1}, Shader.TileMode.CLAMP);
    // Intermediate stops preserve the blue falloff on premultiplied surfaces.
    private final Shader halo = new RadialGradient(224, 264, 178,
            new int[]{0xff36728B, 0xbf30667F, 0x802A5A73, 0x40244D67, 0x001E415B},
            new float[]{16f / 178, 56.5f / 178, 97f / 178, 137.5f / 178, 1}, Shader.TileMode.CLAMP);
    private int lastPercent = -1;
    private String progress;

    ImportPaint() {
        brush.setHinting(Paint.HINTING_OFF);
    }

    private void box(Canvas c, float x, float y, float w, float h, float radius, int color) {
        brush.setColor(color);
        c.drawRoundRect(x, y, x + w, y + h, radius, radius, brush);
    }

    private void star(Canvas c, float x, float y, float size, int color) {
        float inner = .19091883f * size;
        ray.rewind();
        ray.moveTo(x + size, y);
        ray.lineTo(x + inner, y + inner);
        ray.lineTo(x, y + size);
        ray.lineTo(x - inner, y + inner);
        ray.lineTo(x - size, y);
        ray.lineTo(x - inner, y - inner);
        ray.lineTo(x, y - size);
        ray.lineTo(x + inner, y - inner);
        ray.close();
        brush.setColor(color);
        c.drawPath(ray, brush);
    }

    private void text(Canvas c, String label, float x, float y, float size, int color,
                      boolean bold, Paint.Align align, float width) {
        brush.setColor(color);
        brush.setTextSize(size);
        brush.setTextAlign(align);
        brush.setTypeface(bold ? Typeface.DEFAULT_BOLD : Typeface.DEFAULT);
        brush.setTextScaleX(1);
        if (width > 0) {
            float measured = brush.measureText(label);
            if (measured > 0) brush.setTextScaleX(width / measured);
        }
        c.drawText(label, x, y, brush);
    }

    private void button(Canvas c, int x, int w, boolean primary, String label, int span) {
        box(c, x, 349, w, 56, 13, primary ? 0xffAE7833 : 0xff273857);
        box(c, x, 346, w, 55, 13, primary ? GOLD : 0xff344768);
        box(c, x + 15, 359, 29, 29, 14.5f, primary ? 0xff18233B : 0xffC6DAEC);
        text(c, primary ? "A" : "B", x + 29.5f, 379, 16, primary ? GOLD : 0xff263753,
                true, Paint.Align.CENTER, 11.5f);
        text(c, label, x + 56, 380, 18, primary ? 0xff142239 : 0xffF1F8FF,
                true, Paint.Align.LEFT, span);
    }

    private void cartridge(Canvas c, boolean error) {
        brush.setShader(halo);
        c.drawRect(28, 66, 412, 460, brush);
        brush.setShader(null);
        star(c, 109, 195, 9, 0xff87D8E3);
        star(c, 331, 142, 14, 0xff87D8E3);
        star(c, 97, 339, 5, 0xff87D8E3);
        star(c, 357, 296, 7, 0xff87D8E3);
        star(c, 291, 392, 9, 0xff87D8E3);
        star(c, 164, 127, 5, 0xff87D8E3);
        int save = c.save();
        c.translate(220, 267);
        c.rotate(-9.167325f);
        box(c, -91, -92, 182, 205, 20, 0xff081931);
        box(c, -91, -101, 182, 205, 20, 0xff719BB9);
        box(c, -91, -105, 182, 199, 20, 0xffB3D5EB);
        box(c, -76, -91, 152, 123, 11, 0xff385370);
        box(c, -71, -86, 142, 113, 8, 0xff1B2B48);
        box(c, -59, -73, 118, 86, 6, 0xff274462);
        star(c, 0, -29, 33, error ? 0xffFF9288 : GOLD);
        star(c, 34, -53, 8, 0xffA8EEFF);
        star(c, -40, -7, 7, 0xffA8EEFF);
        box(c, -60, 47, 120, 54, 6, 0xff37506A);
        for (int i = 0; i < 8; i++) box(c, -51 + i * 13, 57, 9, 38, 2, 0xffFFDB85);
        c.restoreToCount(save);
    }

    void draw(Canvas c, int state, int percent, String version) {
        if (state < 0 || state >= TITLES.length) throw new IllegalArgumentException("unknown import state");
        boolean error = state >= 2;
        brush.setShader(sky);
        c.drawRect(0, 0, 960, 540, brush);
        brush.setShader(null);
        for (int i = 1; i < 76; i++) {
            int x = i * 157 % 948;
            int y = i * 113 % 516;
            if ((x > 395 && y > 95 && y < 435) || (y < 90 && x < 210)) continue;
            box(c, x, y, 2, 2, 1, 0xff385477);
        }
        box(c, 42, 34, 26, 10, 3, 0xff81E3DF);
        box(c, 42, 47, 26, 10, 3, GOLD);
        text(c, "Sky Player", 81, 53, 20.5f, 0xffE4F6FF, true, Paint.Align.LEFT, 107);
        cartridge(c, error);
        text(c, "ÉDITION EUROPÉENNE", 433, 154, 14, 0xff87E2DC, true, Paint.Align.LEFT, 159);
        text(c, TITLES[state], 430, 212, 41.5f, error ? 0xffFFB3A5 : LIGHT,
                true, Paint.Align.LEFT, TITLE_WIDTH[state]);
        text(c, NOTES[state], 433, 260, 19.5f, BODY, false, Paint.Align.LEFT, NOTE_WIDTH[state]);
        if (state == 1) {
            int p = Math.max(0, Math.min(100, percent));
            if (lastPercent != p) {
                lastPercent = p;
                progress = p + " %";
            }
            box(c, 433, 293, 365, 8, 4, 0xff314361);
            if (p > 0) box(c, 433, 293, Math.round(365 * p / 100f), 8, 4, 0xff80E7D8);
            text(c, progress, 863, 303, 18, 0xff9EEADE, true, Paint.Align.RIGHT,
                    p == 100 ? 51 : p < 10 ? 31 : 41);
            button(c, 433, 145, false, "Annuler", 68);
        } else {
            text(c, error ? "Aucune sauvegarde n’a été modifiée." : "Une copie restera sur cet appareil.",
                    433, 291, 19.5f, BODY, false, Paint.Align.LEFT, error ? 330.5f : 307);
            button(c, 433, 240, true, error ? "Réessayer" : "Choisir un fichier", error ? 90 : 148);
            button(c, 687, 140, false, "Quitter", 59);
        }
        text(c, version, 928, 517, 14, 0xff8FA6C3, false, Paint.Align.RIGHT, 0);
    }
}
