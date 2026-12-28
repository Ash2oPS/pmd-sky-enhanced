package org.skyfoundation.player;

import android.graphics.Canvas;
import android.view.MotionEvent;
import android.view.View;

/** HUD-free, primary display only. All touch tests share the draw transform. */
final class ImportView extends View {
    private final ImportActivity owner;
    private final ImportPaint paint = new ImportPaint();
    private final String version;
    private float scale, left, top;
    private int pressed, initial, finger;

    ImportView(ImportActivity host) {
        super(host);
        owner = host;
        version = ImportActivity.version(host);
        setClickable(true);
        setFocusable(true);
        setContentDescription("Choisir un fichier de jeu");
    }

    @Override protected void onSizeChanged(int width, int height, int oldWidth, int oldHeight) {
        pressed = 0;
        scale = Math.min(width / 960f, height / 540f);
        left = (width - 960 * scale) / 2f;
        top = (height - 540 * scale) / 2f;
    }

    @Override protected void onDraw(Canvas canvas) {
        canvas.drawColor(0xff10182b);
        if (scale <= 0 || owner.state == ImportActivity.CHECKING) return;
        int saved = canvas.save();
        canvas.translate(left, top);
        canvas.scale(scale, scale);
        canvas.clipRect(0, 0, 960, 540);
        paint.draw(canvas, owner.state, owner.percent, version);
        canvas.restoreToCount(saved);
    }

    private int hit(MotionEvent e) {
        if (scale <= 0 || owner.state == ImportActivity.CHECKING) return 0;
        float x = (e.getX() - left) / scale;
        float y = (e.getY() - top) / scale;
        if (!(y >= 346 && y < 405)) return 0;
        if (owner.state == ImportActivity.BUSY) return x >= 433 && x < 578 ? 2 : 0;
        if (x >= 433 && x < 673) return 1;
        return x >= 687 && x < 827 ? 2 : 0;
    }

    @Override public boolean onTouchEvent(MotionEvent e) {
        switch (e.getActionMasked()) {
            case MotionEvent.ACTION_DOWN:
                initial = owner.state;
                finger = e.getPointerId(0);
                pressed = hit(e);
                return pressed != 0;
            case MotionEvent.ACTION_MOVE:
            case MotionEvent.ACTION_UP:
                if (initial != owner.state || e.getPointerCount() != 1
                        || finger != e.getPointerId(0) || hit(e) != pressed) pressed = 0;
                if (e.getActionMasked() == MotionEvent.ACTION_UP) {
                    int action = pressed;
                    pressed = 0;
                    if (action == 1) performClick();
                    else if (action == 2) owner.back();
                }
                break;
            default:
                pressed = 0;
        }
        return true;
    }

    @Override public boolean performClick() {
        super.performClick();
        if (owner.state == ImportActivity.BUSY) owner.back();
        else owner.choose();
        return true;
    }

    @Override public void onWindowFocusChanged(boolean focused) {
        if (!focused) pressed = 0;
        super.onWindowFocusChanged(focused);
    }
}
