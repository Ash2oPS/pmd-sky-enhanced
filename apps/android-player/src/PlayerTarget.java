package org.skyfoundation.player;

/** Both main renderers consume the same validated atlas, timing and rectangles. */
interface PlayerTarget {
    void resize(int width, int height);
    void upload(int[] pixels, int width, int height);
    void draw(int[] commands, int count, int phase, boolean composite);
    /** Present the scene and all overlay rectangles together, or decline without posting. */
    default boolean relief(int[] words, int used, int phase, boolean fresh,
            int[] overlay, int count, PlayerCamera camera) {
        return false;
    }
}
