package org.skyfoundation.player;

/** Both main renderers consume the same validated atlas, timing and rectangles. */
interface PlayerTarget {
    void resize(int width, int height);
    void upload(int[] pixels, int width, int height);
    void draw(int[] commands, int count, int phase, boolean composite);
}
