package org.skyfoundation.player;

/** Standalone controller and touch checks. No Android runtime or cartridge. */
public final class PlayerOptionsCheck {
    private static void check(boolean ok) {
        if (!ok) throw new AssertionError();
    }

    public static void main(String[] args) {
        PlayerOptions.Clicks clicks = new PlayerOptions.Clicks();
        for (boolean right : new boolean[]{true, false}) {
            check(clicks.event(3, right, true, 0) == PlayerOptions.NONE);
            check(clicks.event(3, right, true, 10) == PlayerOptions.NONE);
            check(clicks.event(3, !right, true, 900) == PlayerOptions.MENU);
            check(clicks.event(3, right, false, 920) == PlayerOptions.NONE);
            check(clicks.event(3, !right, false, 940) == PlayerOptions.NONE);
        }
        check(clicks.event(0, true, true, 10) == PlayerOptions.NONE);
        check(clicks.event(0, true, false, 609) == PlayerOptions.LAYOUT);
        check(clicks.event(0, true, true, 10) == PlayerOptions.NONE);
        check(clicks.event(0, true, false, 610) == PlayerOptions.DEPTH);
        check(clicks.event(0, false, true, 10) == PlayerOptions.NONE);
        check(clicks.event(0, false, false, 20) == PlayerOptions.RATE);
        clicks.event(0, false, true, 11);
        check(clicks.event(1, true, true, 12) == PlayerOptions.NONE);
        clicks.clear();
        check(clicks.event(1, true, false, 15) == PlayerOptions.NONE);

        PlayerOptions m = new PlayerOptions(1, true, true, false, false);
        m.move(0, -1);
        check(m.audio == 0);
        m.tap(PlayerOptions.hit(735, 240));
        check(m.audio == 2);
        m.tap(PlayerOptions.hit(1080, 240));
        check(m.audio == 0);
        m.move(-1, 0);
        check(m.row == PlayerOptions.VISUALS);
        m.move(0, 1);
        check(m.tap(PlayerOptions.hit(310, 602)) == PlayerOptions.APPLY);
        m.move(-1, 0);
        check(m.row == 4 && !m.realtime);
        m.move(0, -1);
        check(m.realtime);
        m.move(0, 1);
        check(!m.realtime);
        m.tap(PlayerOptions.hit(310, 526));
        check(m.row == 4 && m.realtime);
        m.move(-1, 0);
        check(m.row == 3);
        m.move(0, 1);
        check(m.depth);
        m.tap(PlayerOptions.hit(1050, 298));
        check(!m.adaptive && m.row == 1);
        m.tap(PlayerOptions.hit(740, 450));
        check(m.row == 3 && m.depth);
        m.tap(PlayerOptions.hit(1100, 374));
        check(!m.smooth);
        m.tap(PlayerOptions.hit(1125, 526));
        check(m.row == 4 && !m.realtime && !m.adaptive);
        m.move(1, 0);
        check(m.row == PlayerOptions.VISUALS);
        m.move(1, 0);
        check(m.row == 0);
        m.tap(PlayerOptions.hit(320, 245));
        check(m.row == 0 && m.audio == 0);
        check(m.tap(PlayerOptions.hit(220, 980)) == PlayerOptions.APPLY);
        check(m.tap(PlayerOptions.hit(830, 980)) == PlayerOptions.CANCEL);
        for (float y : new float[]{0, 184, 641, 730, 927, 1052, 1080}) {
            check(PlayerOptions.hit(310, y) == -1);
        }
        check(PlayerOptions.hit(59, 960) == -1 && PlayerOptions.hit(1180, 960) == -1);
        // Check both sides of each half-open action, row and arrow boundary.
        for (int row = 0; row < 6; row++) {
            int top = 185 + row * 76;
            int start = 3 + row * 3;
            for (float y : new float[]{top, Math.nextDown(top + 76f)}) {
                check(PlayerOptions.hit(60, y) == start);
                check(PlayerOptions.hit(Math.nextDown(650f), y) == start);
                check(PlayerOptions.hit(650, y) == start + 1);
                check(PlayerOptions.hit(Math.nextDown(840f), y) == start + 1);
                check(PlayerOptions.hit(840, y) == start + 2);
                check(PlayerOptions.hit(Math.nextDown(1180f), y) == start + 2);
            }
        }
        for (float y : new float[]{928, Math.nextDown(1052f)}) {
            check(PlayerOptions.hit(Math.nextDown(60f), y) == -1);
            check(PlayerOptions.hit(60, y) == PlayerOptions.APPLY);
            check(PlayerOptions.hit(Math.nextDown(620f), y) == PlayerOptions.APPLY);
            check(PlayerOptions.hit(620, y) == PlayerOptions.CANCEL);
            check(PlayerOptions.hit(Math.nextDown(1180f), y) == PlayerOptions.CANCEL);
            check(PlayerOptions.hit(1180, y) == -1);
        }
        System.out.println("PASS options");
    }
}
