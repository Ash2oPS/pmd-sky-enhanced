package org.skyfoundation.player;

import android.content.Context;
import android.graphics.Canvas;
import android.view.MotionEvent;
import android.view.View;
import android.view.animation.AlphaAnimation;
import android.view.animation.DecelerateInterpolator;

/** Sibling above the SurfaceView. No additional producer on either game surface. */
final class PlayerOptionsView extends View {
    private final PlayerOptionsPaint paint = new PlayerOptionsPaint();
    private final PlayerActivity owner;
    private final PlayerOptions options;
    private final int[] font;
    private int pressed = -1, device, pointer;

    PlayerOptionsView(Context context, PlayerActivity owner, PlayerOptions options, int[] font) {
        super(context);
        this.owner = owner;
        this.options = options;
        this.font = font;
        setBackgroundColor(0xff000000);
    }

    private float scale() { return Math.min(getWidth() / 1240f, getHeight() / 1080f); }

    // ViewGroup draws the retiring child without keeping it as an input
    // target. Controls work immediately, even while the menu is fading in.
    void transition(boolean opening) {
        if (!android.animation.ValueAnimator.areAnimatorsEnabled()) return;
        AlphaAnimation fade = new AlphaAnimation(opening ? 0f : 1f, opening ? 1f : 0f);
        animate(fade, opening);
    }

    void pageChanged(boolean entering) {
        if (android.animation.ValueAnimator.areAnimatorsEnabled()) {
            animate(new AlphaAnimation(.55f, 1f), entering);
        }
    }

    private void animate(AlphaAnimation fade, boolean opening) {
        fade.setDuration(opening ? 95 : 85);
        fade.setInterpolator(new DecelerateInterpolator());
        startAnimation(fade);
    }

    @Override protected void onDraw(Canvas canvas) {
        float s = scale();
        if (s <= 0) return;
        int saved = canvas.save();
        canvas.translate((getWidth() - 1240*s)/2, (getHeight() - 1080*s)/2);
        canvas.scale(s, s);
        canvas.clipRect(0, 0, 1240, 1080);
        paint.draw(canvas, font, options);
        canvas.restoreToCount(saved);
    }

    void cancelTouch() { pressed = -1; }
    void cancelDevice(int id) { if (device == id) cancelTouch(); }

    @Override protected void onSizeChanged(int w, int h, int oldw, int oldh) {
        super.onSizeChanged(w, h, oldw, oldh);
        cancelTouch();
    }

    private int hit(float x, float y, float s) {
        x = (x - getWidth()/2f)/s + 620;
        y = (y - getHeight()/2f)/s + 540;
        return options.art.page == PlayerVisuals.OPTIONS ? PlayerOptions.hit(x, y) : options.art.hit(x, y);
    }

    @Override public boolean onTouchEvent(MotionEvent event) {
        float s = scale();
        int action = event.getActionMasked();
        if (!owner.acceptsOptions(this) || s <= 0 || action == MotionEvent.ACTION_CANCEL
                || event.getPointerCount() != 1) {
            cancelTouch();
            return true;
        }
        int hit = hit(event.getX(), event.getY(), s);
        if (action == MotionEvent.ACTION_DOWN) {
            // Separate touch devices can each report a single-pointer DOWN.
            if (pressed >= 0) {
                cancelTouch();
                return true;
            }
            pressed = hit;
            pointer = event.getPointerId(0);
            device = event.getDeviceId();
        } else if (event.getPointerId(0) != pointer || event.getDeviceId() != device) {
            cancelTouch();
        } else if (action == MotionEvent.ACTION_UP) {
            if (pressed == hit && hit >= 0) {
                int result = options.tap(hit);
                if (result == PlayerVisuals.PICK) owner.pickVisuals();
                else if (result != PlayerOptions.NONE) owner.finishOptions(result == PlayerOptions.APPLY);
                else invalidate();
            }
            cancelTouch();
        } else if (action == MotionEvent.ACTION_MOVE && hit == pressed && pressed >= 0) {
            // A single batched move may cross a control boundary and come back.
            for (int i = 0; i < event.getHistorySize(); i++) {
                if (hit(event.getHistoricalX(i), event.getHistoricalY(i), s) != pressed) {
                    cancelTouch();
                    break;
                }
            }
        } else cancelTouch();
        return true;
    }
}
