package org.skyfoundation.player;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Rect;
import android.graphics.drawable.GradientDrawable;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.text.InputFilter;
import android.text.InputType;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.ViewConfiguration;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.view.animation.DecelerateInterpolator;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodManager;
import android.widget.EditText;
import android.widget.FrameLayout;

/** Canvas overlay above an idle game surface. Only the main panel is interactive. */
final class PlayerSavePanel extends FrameLayout {
    private final PlayerSaves owner;
    private final int width, slop;
    private final Rect dest = new Rect();
    private final Paint paint = new Paint(0);
    private final Handler clock = new Handler(Looper.getMainLooper());
    private final Runnable tick = this::advancePose;
    private final Runnable smileTick = this::showSmile;
    private PlayerSaves.Sleep sleep;
    private PlayerSaves.Smile smile;
    private boolean smiling;
    private long smileDeadline, smileRemaining;
    private boolean visible, alternate;
    private long deadline, remaining;
    private Bitmap image;
    private EditText editor;
    private int keyboardHeight;
    private int pointer = -1, device;
    private int startX, startY, lowX, highX, lowY, highY;

    PlayerSavePanel(FrameLayout host, PlayerSaves owner, int width) {
        super(host.getContext());
        this.owner = owner;
        this.width = width;
        // Android Q and newer enable bitmap filtering even on new Paint(0).
        paint.setFilterBitmap(false);
        slop = ViewConfiguration.get(getContext()).getScaledTouchSlop();
        setBackgroundColor(0xff000000);
        setWillNotDraw(false);
        // Keep the last native menu visible until the first pair is ready.
        setAlpha(0f);
        animate().setDuration(125).setInterpolator(new DecelerateInterpolator());
        host.addView(this, -1, -1);
    }

    void present(Bitmap next, String name, boolean transition, PlayerSaves.Sleep animation,
            PlayerSaves.Smile expression) {
        cancelTouch();
        if (image == null || transition) {
            animate().cancel();
            setAlpha(image == null ? 0f : Math.min(.78f, getAlpha()));
            animate().alpha(1f).start();
        }
        image = next;
        if (animation != sleep) {
            clearSleep();
            sleep = animation;
        }
        if (expression != smile) {
            clearSmile();
            smile = expression;
        }
        if (name == null) closeEditor();
        else if (editor == null) edit(name);
        syncSleep();
        invalidate();
    }

    void fadeOut(Runnable complete) {
        cancelTouch();
        clearSleep();
        clearSmile();
        closeEditor();
        animate().cancel();
        if (!isAttachedToWindow()) {
            if (complete != null) complete.run();
            return;
        }
        animate().alpha(0f).withEndAction(complete).start();
    }

    void detach() {
        cancelTouch();
        clearSleep();
        clearSmile();
        closeEditor();
        animate().cancel();
        if (getParent() != null) ((ViewGroup) getParent()).removeView(this);
        image = null;
    }

    @Override public void onVisibilityAggregated(boolean shown) {
        super.onVisibilityAggregated(shown);
        visible = shown;
        syncSleep();
    }

    @Override protected void onDetachedFromWindow() {
        visible = false;
        cancelTouch();
        syncSleep();
        super.onDetachedFromWindow();
    }

    private void clearSleep() {
        if (deadline != 0) clock.removeCallbacks(tick);
        deadline = remaining = 0;
        sleep = null;
        alternate = false;
    }

    private void clearSmile() {
        if (smileDeadline != 0) clock.removeCallbacks(smileTick);
        smileDeadline = smileRemaining = 0;
        smile = null;
        smiling = false;
    }

    private void syncSmile() {
        if (smile == null || smiling) return;
        if (!visible || dest.isEmpty() || !owner.ready()) {
            if (smileDeadline != 0) {
                clock.removeCallbacks(smileTick);
                smileRemaining = Math.max(1, smileDeadline - SystemClock.uptimeMillis());
                smileDeadline = 0;
            }
        } else if (smileDeadline == 0) {
            long delay = smileRemaining > 0 ? smileRemaining : smile.ms;
            smileRemaining = 0;
            smileDeadline = SystemClock.uptimeMillis() + delay;
            if (!clock.postAtTime(smileTick, smileDeadline)) smileDeadline = 0;
        }
    }

    private void showSmile() {
        if (smileDeadline == 0 || SystemClock.uptimeMillis() < smileDeadline) return;
        smileDeadline = 0;
        if (smile == null || !visible || dest.isEmpty() || !owner.ready()) return;
        smiling = true;
        invalidate();
    }

    // At most one wakeup for the next visible pose. A pause preserves the
    // remaining time without charging background time to the animation.
    void syncSleep() {
        syncSmile();
        if (sleep == null) return;
        if (!visible || dest.isEmpty() || !owner.ready()) {
            if (deadline != 0) {
                clock.removeCallbacks(tick);
                remaining = Math.max(1, deadline - SystemClock.uptimeMillis());
                deadline = 0;
            }
        } else if (deadline == 0) {
            long delay = remaining > 0 ? remaining : (alternate ? sleep.secondMs : sleep.firstMs);
            remaining = 0;
            deadline = SystemClock.uptimeMillis() + delay;
            if (!clock.postAtTime(tick, deadline)) deadline = 0;
        }
    }

    private void advancePose() {
        if (deadline == 0 || SystemClock.uptimeMillis() < deadline) return;
        deadline = 0;
        if (sleep == null || !visible || dest.isEmpty() || !owner.ready()) return;
        alternate = !alternate;
        invalidate();
        syncSleep();
    }

    @Override protected void onSizeChanged(int w, int h, int oldw, int oldh) {
        super.onSizeChanged(w, h, oldw, oldh);
        fit();
    }

    @Override public WindowInsets onApplyWindowInsets(WindowInsets insets) {
        if (Build.VERSION.SDK_INT >= 30 && width == PlayerSaves.WIDTH) {
            int height = insets.getInsets(WindowInsets.Type.ime()).bottom;
            if (keyboardHeight != height) {
                keyboardHeight = height;
                if (editor != null) fit();
            }
        }
        return super.onApplyWindowInsets(insets);
    }

    // The full-screen activity is edge-to-edge. Keep both the field and the
    // two action buttons above a docked landscape keyboard on the Thor.
    private void fit() {
        cancelTouch();
        int w = getWidth(), h = Math.max(0, getHeight() - (editor != null ? keyboardHeight : 0));
        float s = Math.min(w / (float) width, h / (float) PlayerSaves.HEIGHT);
        int dw = Math.round(s * width), dh = Math.round(s * PlayerSaves.HEIGHT);
        int x = (w - dw) / 2, y = (h - dh) / 2;
        dest.set(x, y, x + dw, y + dh);
        placeEditor();
        syncSleep();
        invalidate();
    }

    @Override protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        if (image == null || dest.isEmpty()) return;
        // Share the exact raster transform with the backdrop, including at
        // half scale and when the information panel is centered on the top.
        int save = canvas.save();
        canvas.translate(dest.left, dest.top);
        canvas.scale(dest.width() / (float) width, dest.height() / (float) PlayerSaves.HEIGHT);
        canvas.drawBitmap(image, 0, 0, paint);
        if (alternate && sleep != null) {
            canvas.drawBitmap(sleep.alternate, (width - PlayerSaves.DETAIL) / 2, PlayerSaves.SLEEP_Y, paint);
        }
        if (smiling && smile != null) canvas.drawBitmap(smile.faces, smile.x, smile.y, paint);
        canvas.restoreToCount(save);
    }

    boolean editing() { return editor != null; }
    String name() { return editor.getText().toString(); }

    private void edit(String name) {
        EditText field = new EditText(getContext());
        editor = field;
        field.setContentDescription("Nom de la partie");
        field.setSaveEnabled(false);
        field.setImportantForAutofill(IMPORTANT_FOR_AUTOFILL_NO);
        field.setSingleLine(true);
        field.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
                | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
        field.setImeOptions(EditorInfo.IME_ACTION_DONE | EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING
                | EditorInfo.IME_FLAG_NO_EXTRACT_UI);
        field.setFilters(new InputFilter[] { new InputFilter.LengthFilter(24) });
        field.setTextColor(0xffeff8ff);
        field.setText(name);
        field.setOnEditorActionListener((view, action, event) -> {
            if (view == editor && (action == EditorInfo.IME_ACTION_DONE
                    || (action == EditorInfo.IME_NULL && event != null
                        && event.getKeyCode() == KeyEvent.KEYCODE_ENTER))
                    && (event == null || (event.getAction() == KeyEvent.ACTION_DOWN
                        && event.getRepeatCount() == 0 && !event.isCanceled()))) owner.enterName();
            return true;
        });
        addView(field);
        fit();
        field.requestFocus();
        field.selectAll();
        field.post(() -> {
            if (field == editor && owner.ready() && field.hasFocus()) {
                InputMethodManager keyboard = getContext().getSystemService(InputMethodManager.class);
                if (keyboard != null) keyboard.showSoftInput(field, 0);
            }
        });
    }

    private void placeEditor() {
        if (editor == null || dest.isEmpty()) return;
        float unit = dest.width() / (float) width;
        LayoutParams p = new LayoutParams(Math.round(1344 * unit), Math.round(140 * unit),
                Gravity.TOP | Gravity.LEFT);
        p.leftMargin = dest.left + Math.round(288 * unit);
        p.topMargin = dest.top + Math.round(432 * unit);
        editor.setLayoutParams(p);
        GradientDrawable box = new GradientDrawable();
        box.setColor(0xff172338);
        box.setCornerRadius(10 * unit);
        box.setStroke(Math.max(1, Math.round(4 * unit)), 0xff93d6ff);
        editor.setBackground(box);
        editor.setTextSize(TypedValue.COMPLEX_UNIT_PX, 58 * unit);
        int pad = Math.round(38 * unit);
        editor.setPadding(pad, 0, pad, 0);
    }

    private void closeEditor() {
        if (editor == null) return;
        EditText old = editor;
        editor = null;
        old.setOnEditorActionListener(null);
        InputMethodManager keyboard = getContext().getSystemService(InputMethodManager.class);
        if (keyboard != null) keyboard.hideSoftInputFromWindow(old.getWindowToken(), 0);
        removeView(old);
        fit();
    }

    void cancelTouch() { pointer = -1; }
    void cancelDevice(int id) { if (id == device) cancelTouch(); }

    // Use the same letterboxed rectangle for drawing and hit testing. Keep the
    // full footprint, including batched points that left the initial target.
    private int point(float x, float y) {
        if (!(x >= dest.left && x < dest.right && y >= dest.top && y < dest.bottom)) return -1;
        int col = (int) ((x - dest.left) * (double) width / dest.width());
        int row = (int) ((y - dest.top) * (double) PlayerSaves.HEIGHT / dest.height());
        return row * width + col;
    }

    private void include(int at) {
        if (at < 0) {
            cancelTouch();
            return;
        }
        lowX = Math.min(lowX, at % width);
        highX = Math.max(highX, at % width);
        lowY = Math.min(lowY, at / width);
        highY = Math.max(highY, at / width);
    }

    @Override public boolean onTouchEvent(MotionEvent event) {
        int action = event.getActionMasked();
        if (width != PlayerSaves.WIDTH || !owner.ready() || action == MotionEvent.ACTION_CANCEL
                || event.getPointerCount() != 1 || dest.isEmpty()) {
            cancelTouch();
            return true;
        }
        int at = point(event.getX(), event.getY());
        if (action == MotionEvent.ACTION_DOWN) {
            cancelTouch();
            if (at < 0) return true;
            pointer = event.getPointerId(0);
            device = event.getDeviceId();
            startX = lowX = highX = at % width;
            startY = lowY = highY = at / width;
            return true;
        }
        if (pointer != event.getPointerId(0) || device != event.getDeviceId()
                || (action != MotionEvent.ACTION_MOVE && action != MotionEvent.ACTION_UP)) {
            cancelTouch();
            return true;
        }
        for (int i = 0; i < event.getHistorySize(); i++) {
            include(point(event.getHistoricalX(i), event.getHistoricalY(i)));
        }
        include(at);
        if (pointer == -1 || action != MotionEvent.ACTION_UP) return true;
        cancelTouch();
        int dx = at % width - startX, dy = at / width - startY;
        float limit = Math.max(14f, slop * (float) width / dest.width());
        if (highX - lowX <= limit && highY - lowY <= limit) {
            owner.tap(lowY * width + lowX, highY * width + highX, device);
        } else if (startY < 896 && Math.abs(dy) > Math.max(limit, 32f) && Math.abs(dy) > Math.abs(dx)) {
            int lines = Math.max(1, Math.min(3, Math.round(Math.abs(dy) / 194f)));
            owner.scroll(dy > 0 ? -lines : lines, device);
        }
        return true;
    }

    @Override public boolean onGenericMotionEvent(MotionEvent event) {
        if (width == PlayerSaves.WIDTH && event.getActionMasked() == MotionEvent.ACTION_SCROLL
                && point(event.getX(), event.getY()) >= 0) {
            float value = event.getAxisValue(MotionEvent.AXIS_VSCROLL);
            if (value < 0 || value > 0) owner.scroll(value < 0 ? 1 : -1, event.getDeviceId());
            return true;
        }
        return super.onGenericMotionEvent(event);
    }
}
