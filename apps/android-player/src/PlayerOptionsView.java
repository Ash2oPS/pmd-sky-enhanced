package org.skyfoundation.player;

import android.content.Context;
import android.graphics.Canvas;
import android.view.MotionEvent;
import android.view.View;

/** Sibling above the SurfaceView. No additional producer on either game surface. */
final class PlayerOptionsView extends View {
    private final PlayerOptionsPaint paint = new PlayerOptionsPaint();
    private final PlayerActivity owner;
    private final PlayerOptions options;
    private final int[] font;
    private int pressed = -1;

    PlayerOptionsView(Context context, PlayerActivity owner, PlayerOptions options, int[] font) {
        super(context);
        this.owner = owner;
        this.options = options;
        this.font = font;
        setBackgroundColor(0xff000000);
    }

    private float scale() { return Math.min(getWidth() / 1240f, getHeight() / 1080f); }

    @Override protected void onDraw(Canvas canvas) {
        float s = scale();
        if (s <= 0) return;
        int saved = canvas.save();
        canvas.translate((getWidth() - 1240*s)/2, (getHeight() - 1080*s)/2);
        canvas.scale(s, s);
        canvas.clipRect(0, 0, 1240, 1080);
        paint.draw(canvas, font, options.row, options.audio, options.adaptive,
                options.smooth, options.depth);
        canvas.restoreToCount(saved);
    }

    @Override public boolean onTouchEvent(MotionEvent event) {
        float s = scale();
        int action = event.getActionMasked();
        if (s <= 0 || action == MotionEvent.ACTION_CANCEL || event.getPointerCount() != 1) {
            pressed = -1;
            return true;
        }
        int hit = PlayerOptions.hit((event.getX() - getWidth()/2f)/s + 620,
                (event.getY() - getHeight()/2f)/s + 540);
        if (action == MotionEvent.ACTION_DOWN) pressed = hit;
        else if (action == MotionEvent.ACTION_UP) {
            if (pressed == hit && hit >= 0) {
                int result = options.tap(hit);
                if (result != PlayerOptions.NONE) owner.finishOptions(result == PlayerOptions.APPLY);
                else invalidate();
            }
            pressed = -1;
        } else if (hit != pressed) pressed = -1;
        return true;
    }
}
