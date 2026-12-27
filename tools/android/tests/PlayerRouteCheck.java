package org.skyfoundation.player;

/** Verify routing and inverse hit geometry without a window or graphics driver. */
public final class PlayerRouteCheck implements PlayerTarget {
    private int width, height, rows, y, quads, submissions, uploads, phase;
    private static void require(boolean valid) {
        if (!valid) throw new AssertionError("Panel order or geometry");
    }
    @Override public void resize(int w, int h) { width = w; height = h; }
    @Override public void upload(int[] pixels, int w, int h) {
        require(w > 0 && h > 0 && pixels.length >= w*h);
        rows = h;
        ++uploads;
    }
    @Override public void draw(int[] q, int count, int t, boolean composite) {
        require(count > 0 && width > 0 && height > 0);
        for (int p = 0; p < count * 10; p += 10) {
            require(q[p + 1] + q[p + 3] <= rows && q[p + 2] * q[p + 9] == q[p + 3] * q[p + 8]);
        }
        y = q[1];
        phase = t;
        quads = count;
        ++submissions;
    }

    private void run() {
        PlayerBlitter draw = new PlayerBlitter(this);
        PlayerFrame f = new PlayerFrame();
        int[][] sizes = {{320,240}, {853,480}, {1240,1080}, {1920,1080}, {5120,2160}, {7680,2160}};
        for (int[] size : sizes) {
            PlayerLayout screen = new PlayerLayout(size[0], size[1], false);
            int x = screen.left, v = screen.top;
            for (int role : new int[]{PlayerFrame.GROUND, PlayerFrame.DUNGEON}) {
                f.data[43] = role;
                ++f.serial;
                require(draw.draw(f, screen, true, true, f.due) == 1);
                require(rows == 384 && y == 192 && quads == 1 && phase == PlayerFrame.ONE);
                require(draw.hit(x, v) == 0 && draw.hit(x + screen.width - 1, v + screen.height - 1)
                        == (191 << 8 | 255));
                require(draw.hit(x + screen.width, v) == -1 && draw.hit(x - 1, v) == -1);
                require(draw.draw(f, screen, true, true, f.due) == 0);
                // R3 on a held publication must not reuse a routed texture.
                require(draw.draw(f, screen, false, false, f.due) == 1);
                require(rows == 192 && y == 0 && draw.hit(x, v) == -1);
            }
            f.data[43] = 0;
            ++f.serial;
            require(draw.draw(f, screen, true, true, f.due) == 1);
            require(rows == 192 && y == 0 && quads == 1 && draw.hit(x, v) == -1);
            f.data[43] = 2;
            PlayerLayout single = new PlayerLayout(size[0], size[1], true);
            require(draw.draw(f, single, true, true, f.due) == 1);
            require(rows == 384 && y == 0 && (quads == 1 || quads == 2));
            if (quads == 1) require(draw.hit(single.left, single.top + single.height/2) == 0);
        }
        PlayerLayout view = new PlayerLayout(1920,1080,false);
        f.width = 1920;
        f.height = 1080;
        f.data[4] = 512;
        f.data[5] = 512;
        f.data[6] = 1;
        f.data[7] = 2;
        f.data[8] = 1;
        f.commands[2] = 384;
        f.commands[3] = 216;
        f.commands[4] = 5;
        f.commands[8] = 1920;
        f.commands[9] = 1080;
        f.continuous = true;
        require(draw.draw(f, view, true, true, 0) == 1 && phase == PlayerFrame.ONE);
        f.serial++;
        require(draw.draw(f, view, true, true, 0) == 1 && phase == 0);
        int start = uploads;
        require(draw.draw(f, view, true, true, 8357557) == 2 && phase == 32768);
        require(draw.draw(f, view, true, true, 16715114) == 2 && phase == PlayerFrame.ONE);
        require(uploads == start && submissions == start+2);
        System.out.println("PASS routes=12 sizes=6 submissions=" + submissions + " uploads=" + uploads);
    }
    public static void main(String[] args) { new PlayerRouteCheck().run(); }
}
