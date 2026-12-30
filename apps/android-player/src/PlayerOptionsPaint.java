package org.skyfoundation.player;

import android.graphics.Canvas;
import android.graphics.Paint;

/** Lower-screen menu in the same 1240 x 1080 coordinates as PlayerBoard. */
final class PlayerOptionsPaint {
    private static final int SUN = 0xffd64a, ICE = 0x00e7e7, WHITE = 0xffffff;
    private static final int DIM = 0xa9a9ae, GREEN = 0x8cf594, MUTED = 0xb9c9e2;
    private static final String[] LABELS = {"Profil audio", "Affichage", "Fluidité", "Relief 3D",
            "Rythme en donjon", "Visuels Pokémon"};
    private static final String[] PORTRAITS = {"Origine", "Compléter", "Pack"};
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
        {"Tes alliés et tes ennemis agissent", "même si tu restes sur place."},
        {"Télécharge et choisis les portraits", "et les sprites des Pokémon."}
    };

    private final PlayerInk ink = new PlayerInk();
    private final Paint fill = new Paint(0);
    private final Paint fallback = new Paint(Paint.ANTI_ALIAS_FLAG);
    private Canvas canvas;
    private boolean nativeFace;

    void draw(Canvas canvas, int[] font, PlayerOptions options) {
        this.canvas = canvas;
        nativeFace = font != null && font.length >= 224 * 13 && font[('A' - 32) * 13] > 0;
        PlayerVisuals art = options.art;
        ink.begin(canvas, font);
        try {
            ink.tile();
            panel(16, 112);
            panel(154, 518);
            panel(696, 206);
            panel(928, 124);
            text(art.page == PlayerVisuals.OPTIONS ? "Options Enhanced"
                    : art.page == PlayerVisuals.CREDITS ? "Crédits" : "Visuels Pokémon", 113, 38, 6, SUN);
            centered("En pause", 992, 45, ICE);
            switch (art.page) {
                case PlayerVisuals.OPTIONS: main(options); break;
                case PlayerVisuals.PACK:
                case PlayerVisuals.CLASSIC: pack(art); break;
                case PlayerVisuals.TRANSFER: progress(art); break;
                case PlayerVisuals.CREDITS: credits(art); break;
                default: throw new AssertionError();
            }
        } finally {
            ink.end();
            this.canvas = null;
        }
    }

    private void main(PlayerOptions options) {
        int help = 0;
        for (int i = 0; i < LABELS.length; ++i) {
            int y = PlayerOptions.TOP + 9 + i * PlayerOptions.ROW_HEIGHT;
            boolean unavailable = i == 3 && !options.adaptive;
            String value;
            int index;
            switch (i) {
                case 0: value = AUDIO[options.audio]; index = options.audio; break;
                case 1: value = options.adaptive ? "Adaptatif" : "DS"; index = options.adaptive ? 4 : 3; break;
                case 2: value = options.smooth ? "120 Hz" : "60 Hz"; index = options.smooth ? 6 : 5; break;
                case 3:
                    value = unavailable ? "Indisponible" : options.depth ? "Oui" : "Non";
                    index = unavailable ? 7 : options.depth ? 9 : 8;
                    break;
                case PlayerOptions.RHYTHM:
                    value = options.realtime ? "Temps réel" : "Tour par tour";
                    index = options.realtime ? 11 : 10;
                    break;
                default: value = options.art.active() ? "En cours" : "Ouvrir"; index = 12;
            }
            if (options.row == i) help = index;
            row(LABELS[i], y, 70, options.row == i, false,
                    unavailable ? 0 : i == PlayerOptions.VISUALS ? 1 : 2);
            centered(value, 914, y, unavailable ? DIM : ICE);
        }
        help(HELP[help][0], HELP[help][1]);
        actions(options.row == PlayerOptions.VISUALS ? "Ouvrir" : "Appliquer", "Annuler");
    }

    private void row(String label, int y, int h, boolean selected, boolean locked, int arrows) {
        int color = selected ? SUN : 0x878dac;
        if (selected) {
            rect(96, y + 29 - h/2, 1048, h, 0x323d64);
            arrow(canvas, 161, y + 28, -1, SUN);
        }
        text(label, 192, y, 5, locked ? DIM : selected ? SUN : WHITE);
        if (arrows == 2) arrow(canvas, 699, y + 28, 1, color);
        if (arrows != 0) arrow(canvas, 1125, y + 28, -1, color);
    }

    private void item(PlayerVisuals art, int index, String label, String value) {
        boolean compact = art.page == PlayerVisuals.PACK;
        int y = compact ? PlayerOptions.TOP + 9 + index * PlayerOptions.ROW_HEIGHT
                : 204 + 90 * (index >= PlayerVisuals.UPDATE ? index - 1 : index);
        boolean enabled = art.enabled(index);
        row(label, y, compact ? 70 : 82, enabled && art.row == index, !enabled,
                enabled ? value == null ? 1 : 2 : 0);
        if (value != null) centered(value, 914, y, enabled ? ICE : DIM);
    }

    private void pack(PlayerVisuals art) {
        boolean classic = art.page == PlayerVisuals.CLASSIC;
        int y = classic ? 204 : PlayerOptions.TOP + 9;
        text("SpriteCollab", 192, y, 5, WHITE);
        String status;
        if (art.opening) status = "Ouverture";
        else if (art.unavailable) status = "Indisponible";
        else if (art.phase() == PlayerVisuals.LOADING) status = "Chargement";
        else if (art.phase() == PlayerVisuals.SAVING) status = "Enregistrement";
        else if (art.phase() == PlayerVisuals.INTERRUPTED) status = "Hors ligne";
        else if (art.paused()) status = "En pause";
        else if (art.active()) status = art.percent() + " %";
        else status = art.installed() ? "Installé" : "Non installé";
        centered(status, 914, y, art.installed() && !art.active() && !art.locked() ? GREEN : ICE);
        item(art, PlayerVisuals.PORTRAITS, "Portraits", PORTRAITS[art.faces]);
        item(art, PlayerVisuals.SPRITES, "Sprites", art.sprites == 1 ? "Pack" : "Origine");
        if (!classic) item(art, PlayerVisuals.BROWSE, "Ouvrir PMD Collab", null);
        String label = art.importing() ? "Voir l'installation" : art.active() ? "Voir le téléchargement"
                : !classic ? "Installer le ZIP" : art.installed() ? "Rechercher une mise à jour"
                : "Télécharger et installer";
        item(art, PlayerVisuals.UPDATE, label, null);
        item(art, PlayerVisuals.AUTHORS, "Crédits des artistes", null);
        packHelp(art);
        boolean editing = art.row <= PlayerVisuals.SPRITES;
        String action = editing ? art.fresh ? "Terminer" : "Appliquer"
                : art.row == PlayerVisuals.UPDATE && !art.active() && (!classic || !art.installed())
                ? "Installer" : "Ouvrir";
        String back = (editing && !art.fresh && !art.locked()) || art.opening ? "Annuler" : "Retour";
        if (classic) {
            actions(art.enabled(art.row) ? action : null, back);
            return;
        }
        if (art.enabled(art.row)) {
            text("A", 121, 960, 5, ICE);
            text(action, 174, 960, 5, WHITE);
        }
        if (!art.locked() && !art.unavailable) {
            text("X", 464, 960, 5, ICE);
            text("Autre pack", 517, 960, 5, WHITE);
        }
        text("B", 868, 960, 5, ICE);
        text(back, 920, 960, 5, WHITE);
    }

    private void packHelp(PlayerVisuals art) {
        if (art.unavailable) help("Visuels indisponibles.", "Ferme puis rouvre les options.");
        else if (art.opening) help("Ouverture du fichier.", "Tu peux annuler avec B.");
        else if (art.locked()) help("Patiente un instant.", "Tu peux fermer ce menu.");
        else if (art.row == PlayerVisuals.AUTHORS) help("Consulte la source du pack", "et les crédits des artistes.");
        else if (art.saveError && art.row <= 2)
            help("Réglages non enregistrés.", "Vérifie l'espace disponible.");
        else if (art.page == PlayerVisuals.PACK) zipHelp(art);
        else if (art.importing()) help("Installation en cours.", "Tu peux reprendre ta partie.");
        else if (art.row == 1) {
            if (art.faces == 0) help("Tous les portraits du jeu restent", "inchangés.");
            else if (art.faces == 1) help("Garde les portraits d'origine.", "Ajoute les expressions manquantes.");
            else help("Alternatif, AltColor, classique.", "Sinon, le portrait d'origine.");
        } else if (art.row == 2) {
            if (art.sprites == 0) help("Garde les sprites du jeu, même", "si le pack est installé.");
            else help("Alternatif, AltColor, classique.", "Sinon, l'animation d'origine.");
        } else if (art.active()) help("Consulte la progression", "ou suspends le téléchargement.");
        else if (art.fileError) help("Impossible de lire ce fichier.", "X  Choisir .skypack ou .skysource");
        else if (art.phase() == PlayerVisuals.STORAGE)
            help("Vérifie l'espace disponible.", "X  Changer de source");
        else if (art.phase() == PlayerVisuals.INVALID)
            help("Pack invalide ou incomplet.", "X  Choisir .skypack ou .skysource");
        else if (art.phase() == PlayerVisuals.CURRENT)
            help("Ce pack est déjà à jour.", "X  Changer de source");
        else if (art.installed()) help("Le pack actuel reste disponible.", "X  Changer de source");
        else help("Les dessins d'origine restent", "disponibles à tout moment.");
    }

    private void zipHelp(PlayerVisuals art) {
        if (art.row == PlayerVisuals.BROWSE) {
            if (art.browserError) help("Navigateur indisponible.", "Tu peux choisir un ZIP local.");
            else help("Sur GitHub, choisis Code,", "puis Download ZIP.");
        } else if (art.row == PlayerVisuals.UPDATE) {
            if (art.active()) help(art.importing() ? "Installation en cours." : "Téléchargement en cours.",
                    "Tu peux reprendre ta partie.");
            else if (art.fileError || art.phase() == PlayerVisuals.INVALID_ZIP)
                help("Ce ZIP est incomplet ou illisible.", "Choisis une autre archive.");
            else if (art.phase() == PlayerVisuals.STORAGE)
                help("Vérifie l'espace disponible.", "Puis réessaie l'installation.");
            else help("Choisis le ZIP téléchargé.", "Inutile de le décompresser.");
        } else if (art.fresh && art.phase() == PlayerVisuals.IMPORTED_PARTIAL)
            help("Visuels compatibles activés.", "Certains dessins restent d'origine.");
        else if (art.fresh) help("Les nouveaux visuels sont actifs.", "Tu peux reprendre ta partie.");
        else if (art.row == PlayerVisuals.PORTRAITS) help("Choisis les portraits à utiliser.", "Valide avec A.");
        else help("Choisis les animations à utiliser.", "Valide avec A.");
    }

    static String importStep(int progress) {
        if (progress < 20) return "Vérification du ZIP";
        if (progress < 43) return "Préparation des portraits";
        if (progress < 91) return "Préparation des animations";
        return "Installation des visuels";
    }

    private void progress(PlayerVisuals art) {
        boolean broken = art.phase() == PlayerVisuals.INTERRUPTED;
        boolean verify = art.phase() == PlayerVisuals.VERIFYING;
        text(art.cancelling ? "Annulation" : broken ? "Connexion perdue" : art.paused() ? "En pause"
                : verify ? "Vérification" : art.importing() ? "Installation" : "Téléchargement",
                145, 215, 5, broken ? 0xff9986 : WHITE);
        centered(art.percent() + " %", 1005, 215, ICE);
        rect(141, 308, 958, 54, 0x080808);
        rect(146, 313, 948, 44, 0x444a68);
        rect(151, 318, 938, 34, 0x222c49);
        int width = (930 * art.percent() + 50) / 100;
        rect(155, 322, width, 26, ICE);
        rect(155, 322, width, 6, 0xa8ffff);
        rect(155, 342, width, 6, 0x188fa6);
        text(art.importing() ? importStep(art.percent()) : "Pack SpriteCollab", 145, 389, 5, MUTED);
        if (!verify && !art.cancelling) {
            if (!art.importing())
                item(art, PlayerVisuals.UPDATE, art.paused() ? "Reprendre" : "Mettre en pause", null);
            item(art, PlayerVisuals.AUTHORS,
                    art.importing() ? "Annuler l'installation" : "Annuler le téléchargement", null);
        }
        if (art.cancelling) help("Annulation en cours.", "Tu peux fermer ce menu.");
        else if (broken) help("Les fichiers reçus sont conservés.", "Reprends dès que tu es en ligne.");
        else if (art.paused()) help("Tu peux fermer ce menu et", "reprendre plus tard.");
        else if (verify) help("Tu peux reprendre ta partie.", "La vérification continue.");
        else if (art.importing()) help("Tu peux reprendre ta partie.", "L'installation continue.");
        else help("Tu peux reprendre ta partie.", "Le téléchargement continue.");
        actions(verify || art.cancelling ? null :
                art.row == PlayerVisuals.AUTHORS ? "Annuler" : art.paused() ? "Reprendre" : "Pause", "Retour");
    }

    private void credits(PlayerVisuals art) {
        if (art.count() == 0) {
            text("PMDCollab", 147, 214, 6, SUN);
            text("SpriteCollab", 147, 313, 5, ICE);
            text("Contributions des artistes", 147, 406, 5, WHITE);
            text("CC BY-NC 4.0", 147, 490, 5, WHITE);
            help("La liste des artistes dépend", "des fichiers du pack installé.");
        } else {
            for (int i = 0; i < art.lines.length; ++i) {
                String line = art.lines[i];
                int y = 204 + 90 * i;
                // Preserve artist names outside the cartridge's alphabet.
                boolean local = nativeFace;
                for (int j = 0; j < line.length() && local; ++j) local = line.charAt(j) <= 255;
                if (local) {
                    int size = Math.min(5, 990 / Math.max(1, ink.len(line)));
                    text(line, 128, y + (5 - size) * 5, size, WHITE);
                } else systemText(line, 128, y, 5, WHITE, false);
            }
            int page = art.first / art.lines.length + 1;
            int pages = (art.count() - 1) / art.lines.length + 1;
            centered("Page " + page + " / " + pages, 620, 738, ICE);
            centered("Crédits des artistes", 620, 808, WHITE);
            if (page > 1) arrow(canvas, 141, 795, 1, SUN);
            if (page < pages) arrow(canvas, 1125, 795, -1, SUN);
        }
        actions(art.first + art.lines.length < art.count() ? "Suite" : "Retour", "Retour");
    }

    private void rect(int x, int y, int width, int height, int color) {
        fill.setColor(0xff000000 | color);
        canvas.drawRect(x, y, x + width, y + height, fill);
    }

    private void help(String first, String second) {
        text(first, 119, 738, 5, WHITE);
        text(second, 119, 808, 5, WHITE);
    }

    private void actions(String confirm, String back) {
        if (confirm != null) {
            text("A", 164, 960, 5, ICE);
            text(confirm, 221, 960, 5, WHITE);
        }
        text("B", 740, 960, 5, ICE);
        text(back, 797, 960, 5, WHITE);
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

    private void text(String value, int x, int y, int scale, int color) {
        text(value, x, y, scale, color, false);
    }

    private void centered(String value, int x, int y, int color) {
        text(value, x, y, 5, color, true);
    }

    private void text(String value, int x, int y, int scale, int color, boolean center) {
        if (nativeFace) {
            if (center) x -= ink.len(value) * scale / 2;
            ink.line(value, x, y, scale, color, 0);
            return;
        }
        systemText(value, x, y, scale, color, center);
    }

    private void systemText(String value, int x, int y, int scale, int color, boolean center) {
        // The game can still be loading, or the native layout can omit the font.
        fallback.setTextSize(9 * scale);
        int available = center ? 2 * Math.min(x - 100, 1140 - x) : 1140 - x;
        float width = fallback.measureText(value);
        if (width > available) fallback.setTextSize(9 * scale * available / width);
        fallback.setColor(0xff000000 | color);
        fallback.setTextAlign(center ? Paint.Align.CENTER : Paint.Align.LEFT);
        canvas.drawText(value, x, y + 9 * scale, fallback);
    }
}
