package org.skyfoundation.player;

import android.app.Activity;
import android.app.Presentation;
import android.content.Intent;
import android.content.SharedPreferences;
import android.hardware.display.DisplayManager;
import android.hardware.input.InputManager;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;
import android.util.SparseBooleanArray;
import android.view.Display;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.window.OnBackInvokedDispatcher;
import java.util.Locale;
import java.util.concurrent.atomic.AtomicLong;
import java.util.concurrent.locks.LockSupport;

/** Local foreground host. All guest state and game pixels belong to Rust. */
public final class PlayerActivity extends Activity implements DisplayManager.DisplayListener,
        InputManager.InputDeviceListener {
    static final String TAG = "SkyPlayer";
    private static final String RHYTHM = "dungeon.realtime";
    private static final Object SESSION = new Object();
    // Headless replays use open. Interactive sessions enter through openMenu.
    static native long open(String filesDir, int audioProfile);
    static native long openMenu(String filesDir, int audioProfile);
    static native int home(long handle, int status, String snapshot);
    static native int choose(long handle, int command, int first, int last,
            String name, boolean single, int offsetMinutes, int[] pixels);
    static native int atMenu(long handle);
    static native int audio(long handle, int profile);
    static native int poll(long handle, long elapsed);
    static native int frame(long handle, int keys, int touchX, int touchY,
            int width, int height, int flags, int[] pixels, short[] samples,
            int[] atlas, int[] commands, int[] map, int[] data);
    static native int relief(long handle, int[] words);
    static native int moves(long handle, int[] pixels, int refresh);
    // The generation identifies a thread-safe pack manager, never the guest.
    static native int visuals(long handle, int command, int arg, int[] out, char[] text);
    static native int flush(long handle, long elapsed);
    static native void close(long handle);

    private final PlayerInput input = new PlayerInput();
    private final AtomicLong primaryPosts = new AtomicLong(), secondaryPosts = new AtomicLong();
    private final AtomicLong phases = new AtomicLong();
    private final Handler main = new Handler(Looper.getMainLooper());
    final PlayerFeed feed = new PlayerFeed();
    private final Engine engine = new Engine();
    private DisplayManager displays;
    private InputManager devices;
    private PlayerSurface primary;
    private PlayerMoves diamond;
    private PlayerNotice notice;
    private volatile PlayerSurface secondary;
    private Presentation presentation;
    private boolean resumed;
    private SharedPreferences displayOptions;
    private volatile int audioProfile;
    private volatile int[] menuFont;
    private final PlayerOptions.Clicks clicks = new PlayerOptions.Clicks();
    private PlayerOptions options;
    private PlayerOptionsView menu;
    private PlayerVisuals.Bridge visualBridge = PlayerActivity::visuals;
    private final Runnable visualRefresh = this::refreshVisuals;
    private volatile long visualHandle;
    private int pickingVisuals;
    private boolean openingBrowser;
    private PlayerPackSource openingVisuals;
    private volatile PlayerSaves saves;
    PlayerUpdates updates;
    private volatile boolean leavingGame;
    private final SparseBooleanArray heldSticks = new SparseBooleanArray();
    private int suspendedController = -1;
    private boolean enhanced = true, smooth = true;
    private volatile boolean depth, realtime;
    private volatile boolean running;

    @Override public void onCreate(Bundle saved) {
        super.onCreate(saved);
        audioProfile = selectAudioProfile(saved == null ? getIntent() : null);
        displayOptions = getSharedPreferences("display", MODE_PRIVATE);
        enhanced = displayOptions.getBoolean("adaptive", true);
        smooth = displayOptions.getBoolean("smooth", true);
        depth = displayOptions.getBoolean("graphics.depth", false);
        realtime = getSharedPreferences("gameplay", MODE_PRIVATE).getBoolean(RHYTHM, false);
        displays = getSystemService(DisplayManager.class);
        devices = getSystemService(InputManager.class);
        primary = new PlayerSurface(this, this, false);
        primary.output(enhanced, smooth);
        android.widget.FrameLayout root = new android.widget.FrameLayout(this);
        root.addView(primary, -1, -1);
        android.widget.TextView version = new android.widget.TextView(this);
        version.setText(ImportActivity.version(this));
        version.setTextSize(android.util.TypedValue.COMPLEX_UNIT_SP, 10);
        version.setTextColor(0xe6ffffff);
        version.setShadowLayer(3f, 0f, 1f, 0xff10182b);
        int gap = Math.round(6 * getResources().getDisplayMetrics().density);
        version.setPadding(gap, gap, gap, gap);
        root.addView(version, new android.widget.FrameLayout.LayoutParams(
                -2, -2, android.view.Gravity.END | android.view.Gravity.BOTTOM));
        diamond = new PlayerMoves(this);
        root.addView(diamond, -1, -1);
        notice = new PlayerNotice(this);
        root.addView(notice, -1, -1);
        setContentView(root);
        fullscreen(getWindow(), smooth);
        if (Build.VERSION.SDK_INT >= 33) {
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                    OnBackInvokedDispatcher.PRIORITY_DEFAULT, this::back);
        }
        updates = PlayerUpdates.attach(this);
        showSaves();
        engine.start();
    }

    private int selectAudioProfile(Intent intent) {
        SharedPreferences options = getSharedPreferences("audio", MODE_PRIVATE);
        String requested = intent == null ? null : intent.getStringExtra("audio_profile");
        String selected = PlayerAudio.Profile.select(requested,
                options.getString("profile", "enhanced"));
        if (requested != null && requested.equals(selected)) {
            options.edit().putString("profile", selected).apply();
        }
        return PlayerAudio.Profile.id(selected);
    }

    @Override protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        // A live session keeps the same mixer and AudioTrack rate across pauses.
        if (intent.hasExtra("audio_profile") && selectAudioProfile(intent) != audioProfile) {
            Log.i(TAG, "audio profile saved for next launch");
        }
    }

    @SuppressWarnings("deprecation") // Root activities may otherwise remain in the background.
    @Override public void onBackPressed() {
        back();
    }

    @SuppressWarnings("deprecation") // Immersive mode on API 26..29 and edge-to-edge on 30..34.
    static void fullscreen(Window window, boolean high) {
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        WindowManager.LayoutParams params = window.getAttributes();
        params.preferredRefreshRate = high ? 120f : 60f;
        window.setAttributes(params);
        if (Build.VERSION.SDK_INT >= 30) {
            if (Build.VERSION.SDK_INT < 35) window.setDecorFitsSystemWindows(false);
            WindowInsetsController c = window.getInsetsController();
            if (c != null) {
                c.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                c.hide(WindowInsets.Type.systemBars());
            }
        } else {
            window.getDecorView().setSystemUiVisibility(0x1706);
        }
    }

    @Override public void onResume() {
        super.onResume();
        resumed = true;
        openingBrowser = false;
        displays.registerDisplayListener(this, main);
        devices.registerInputDeviceListener(this, main);
        refreshDisplay();
        refreshVisuals();
        updateSession();
    }

    @Override public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (!focused) cancelMenuInput();
        if (focused && primary != null) {
            openingBrowser = false;
            fullscreen(getWindow(), smooth);
            refreshDisplay();
        }
        updateSession();
    }

    @Override public void onPause() {
        cancelMenuInput();
        main.removeCallbacks(visualRefresh);
        resumed = false;
        displays.unregisterDisplayListener(this);
        devices.unregisterInputDeviceListener(this);
        updateSession();
        dropSecondary();
        super.onPause();
    }

    @Override public void onDestroy() {
        if (updates != null) updates.detach(this);
        main.removeCallbacks(visualRefresh);
        cancelSource();
        engine.shutdown();
        if (saves != null) saves.detach();
        saves = null;
        dropSecondary();
        primary.release();
        super.onDestroy();
    }

    private void updateSession() {
        boolean next = !leavingGame && options == null && resumed && hasWindowFocus()
                && !isFinishing() && primary != null && primary.ready();
        if (next == running) return;
        // We unregister the input-device listener in onPause.
        // Compare only a pad that was actually in use before suspension.
        if (!next && realtime && options == null && !leavingGame
                && saves == null && diamond.inDungeon()) {
            int id = input.controller();
            if (id >= 0 && devices.getInputDevice(id) != null) suspendedController = id;
        }
        if (next && suspendedController >= 0) {
            int id = suspendedController;
            suspendedController = -1;
            if (devices.getInputDevice(id) == null) {
                cancelDevice(id);
                openOptions(true);
                return;
            }
        }
        running = next;
        if (!running && notice != null) notice.clear();
        if (diamond != null) diamond.reset();
        primary.cancelTouch();
        if (secondary != null) secondary.cancelTouch();
        input.clear(heldSticks);
        Log.i(TAG, running ? "resume" : "pause");
        engine.activate(running);
        if (saves != null) saves.activate(next);
    }

    void surfaceChanged(PlayerSurface panel) {
        if (panel == secondary) primary.stack(!panel.showing());
        if (panel == primary) updateSession();
        if (panel == primary && diamond != null) {
            if (running && diamond.reservesCorner()) {
                input.retainButtons();
                input.clear(heldSticks);
            }
            diamond.place(primary.originalPanels());
        }
        if (saves != null) saves.layout(secondary);
        placeOptions();
    }

    void submitted(boolean bottom, boolean intermediate) {
        if (intermediate) phases.incrementAndGet();
        (bottom ? secondaryPosts : primaryPosts).incrementAndGet();
    }

    boolean acceptsTouch(PlayerSurface panel) {
        return running && saves == null && (panel == primary || panel == secondary);
    }

    PlayerInput input() { return input; }

    private void cancelMenuInput() {
        clicks.clear();
        // Releases may never arrive after losing focus.
        input.forgetButtons();
        if (options != null) input.clear(heldSticks);
        if (menu != null) menu.cancelTouch();
    }

    boolean acceptsOptions(PlayerOptionsView view) {
        return view != null && view == menu && options != null
                && pickingVisuals == 0 && !openingBrowser && resumed && hasWindowFocus() && !isFinishing();
    }

    private void back() {
        if (diamond != null && diamond.dismiss()) return;
        if (options != null) finishOptions(false);
        else if (saves != null) saves.back();
        else if (running) {
            // Stop the guest and finish any accepted write before deciding
            // whether the native main menu is a safe return to the file list.
            leavingGame = true;
            updateSession();
        } else if (!leavingGame) finishAndRemoveTask();
    }

    private void showSaves() {
        menuFont = null;
        notice.install(null);
        saves = new PlayerSaves(this, primary, engine);
        saves.layout(secondary);
    }

    void updateChanged() {
        if (saves != null) saves.updateChanged();
    }

    boolean updateOpen() {
        return resumed && !isFinishing() && hasWindowFocus() && saves != null && saves.updateOpen();
    }

    PlayerOptions preferences() {
        return new PlayerOptions(audioProfile, enhanced, smooth, depth, realtime);
    }

    void finishSaves(PlayerSaves source, boolean play) {
        if (saves != source) return;
        if (!play) {
            engine.shutdown();
            finishAndRemoveTask();
        } else {
            menuFont = source.menuFont();
            notice.install(source.noticeArt());
        }
        source.detach();
        input.clear();
        clicks.clear();
        if (play && running && depth) primary.warmRelief();
        saves = null;
        LockSupport.unpark(engine);
    }

    private void placeOptions() {
        if (options == null) return;
        PlayerSurface target = secondary != null && secondary.ready() ? secondary : primary;
        android.widget.FrameLayout host = (android.widget.FrameLayout) target.getParent();
        if (host == null || (menu != null && menu.getParent() == host)) return;
        if (menu != null) menu.clearAnimation();
        removeOptions();
        menu = new PlayerOptionsView(target.getContext(), this, options, menuFont);
        host.addView(menu, -1, -1);
    }

    private void openOptions(boolean disconnected) {
        clicks.clear();
        input.retainButtons();
        options = preferences();
        options.art.attach(visualHandle, visualBridge);
        if (disconnected) options.row = PlayerOptions.RHYTHM;
        updateSession();
        placeOptions();
        if (menu != null) menu.transition(true);
        watchVisuals();
    }

    private void watchVisuals() {
        main.removeCallbacks(visualRefresh);
        if (resumed && options != null && options.art.watching()) main.postDelayed(visualRefresh, 125);
    }

    private void repaintVisuals(int page, int phase) {
        if (menu != null) {
            if (page != options.art.page || phase != options.art.phase()) menu.cancelTouch();
            if (page != options.art.page) menu.pageChanged(options.art.page > page);
            menu.invalidate();
        }
        watchVisuals();
    }

    private void refreshVisuals() {
        if (options == null || !resumed || isFinishing()) return;
        int page = options.art.page, phase = options.art.phase();
        if (options.art.poll()) repaintVisuals(page, phase);
        else watchVisuals();
    }

    void otherPack() {
        if (!acceptsOptions(menu)) return;
        PlayerVisuals art = options.art;
        if (art.page == PlayerVisuals.PACK) {
            int phase = art.phase();
            art.classic();
            repaintVisuals(PlayerVisuals.PACK, phase);
        } else if (art.page == PlayerVisuals.CLASSIC) pickVisuals();
    }

    private void browseVisuals() {
        if (!acceptsOptions(menu)) return;
        menu.cancelTouch();
        openingBrowser = true;
        try {
            startActivity(PlayerPackSource.browser());
            options.art.row = PlayerVisuals.UPDATE;
        } catch (RuntimeException unavailable) {
            openingBrowser = false;
            options.art.browserError = true;
        }
    }

    private void pickVisuals() {
        if (!acceptsOptions(menu) || !options.art.pickable() || openingVisuals != null) return;
        boolean zip = options.art.page == PlayerVisuals.PACK;
        pickingVisuals = zip ? PlayerPackSource.PICK_ZIP : PlayerPackSource.PICK;
        menu.cancelTouch();
        try { startActivityForResult(PlayerPackSource.picker(zip), pickingVisuals); }
        catch (RuntimeException unavailable) {
            pickingVisuals = 0;
            options.art.fileError = true;
            menu.invalidate();
        }
    }

    @Override protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        if (pickingVisuals == 0 || request != pickingVisuals) return;
        pickingVisuals = 0;
        boolean zip = request == PlayerPackSource.PICK_ZIP;
        if (options == null || !options.art.pickable() || zip != (options.art.page == PlayerVisuals.PACK)
                || isFinishing() || isDestroyed() || result != RESULT_OK) return;
        android.net.Uri uri = PlayerPackSource.document(data);
        if (uri == null) {
            options.art.fileError = true;
        } else {
            options.art.fileError = false;
            options.art.opening = true;
            openingVisuals = new PlayerPackSource(this, visualBridge, visualHandle, uri, zip);
            openingVisuals.start();
        }
        if (menu != null) menu.invalidate();
    }

    void sourceOpened(PlayerPackSource source, boolean success) {
        if (source != openingVisuals || options == null || isFinishing() || isDestroyed()) return;
        openingVisuals = null;
        int page = options.art.page, phase = options.art.phase();
        options.art.opened(success);
        repaintVisuals(page, phase);
    }

    private boolean cancelSource() {
        pickingVisuals = 0;
        if (openingVisuals != null && !openingVisuals.cancel()) return false;
        openingVisuals = null;
        return true;
    }

    private void removeOptions() {
        if (menu != null) menu.cancelTouch();
        if (menu != null && menu.getParent() != null) {
            ((android.view.ViewGroup) menu.getParent()).removeView(menu);
        }
        menu = null;
    }

    void finishOptions(boolean apply) {
        if (options == null) return;
        PlayerVisuals art = options.art;
        if (art.page != PlayerVisuals.OPTIONS || (apply && options.row == PlayerOptions.VISUALS)) {
            if (pickingVisuals != 0 || openingBrowser) return;
            if (art.opening) {
                if (!apply && cancelSource()) {
                    art.opening = false;
                    if (menu != null) menu.invalidate();
                }
                return;
            }
            int page = art.page, phase = art.phase();
            int action = art.press(apply);
            if (action == PlayerVisuals.PICK) pickVisuals();
            else if (action == PlayerVisuals.BROWSER) browseVisuals();
            repaintVisuals(page, phase);
            return;
        }
        main.removeCallbacks(visualRefresh);
        if (apply) applyPreferences(options);
        options = null;
        if (menu != null) menu.transition(false);
        removeOptions();
        clicks.clear();
        updateSession();
    }

    void applyPreferences(PlayerOptions preferences) {
        audioProfile = preferences.audio;
        enhanced = preferences.adaptive;
        smooth = preferences.smooth;
        depth = preferences.depth;
        realtime = preferences.realtime;
        getSharedPreferences("gameplay", MODE_PRIVATE).edit().putBoolean(RHYTHM, realtime).apply();
        getSharedPreferences("audio", MODE_PRIVATE).edit()
                .putString("profile", PlayerOptions.PROFILES[audioProfile]).apply();
        displayOptions.edit().putBoolean("adaptive", enhanced).putBoolean("smooth", smooth)
                .putBoolean("graphics.depth", depth).apply();
        primary.output(enhanced, smooth);
        if (secondary != null) secondary.output(enhanced, false);
        fullscreen(getWindow(), smooth);
    }

    private void moveOptions(int dy, int dx) {
        if (pickingVisuals != 0 || openingBrowser) return;
        options.move(dy, dx);
        if (menu != null) {
            menu.cancelTouch();
            menu.invalidate();
        }
    }

    private boolean optionKey(int key, boolean press) {
        switch (key) {
            case KeyEvent.KEYCODE_DPAD_UP: if (press) moveOptions(-1, 0); break;
            case KeyEvent.KEYCODE_DPAD_DOWN: if (press) moveOptions(1, 0); break;
            case KeyEvent.KEYCODE_DPAD_LEFT: if (press) moveOptions(0, -1); break;
            case KeyEvent.KEYCODE_DPAD_RIGHT: if (press) moveOptions(0, 1); break;
            case KeyEvent.KEYCODE_BUTTON_A: if (press) finishOptions(true); break;
            case KeyEvent.KEYCODE_BUTTON_B: if (press) finishOptions(false); break;
            case KeyEvent.KEYCODE_BUTTON_X: if (press) otherPack(); break;
            default: return KeyEvent.isGamepadButton(key) || key == KeyEvent.KEYCODE_F6;
        }
        return true;
    }

    @Override public boolean dispatchKeyEvent(KeyEvent event) {
        boolean held = input.menuButton(event, options != null || saves != null);
        // The save list keeps its own text editor and directional repeat.
        if (saves != null) {
            if (held && KeyEvent.isGamepadButton(event.getKeyCode())) return true;
            return saves.key(event) || super.dispatchKeyEvent(event);
        }
        if (held) return true;
        int key = event.getKeyCode();
        boolean down = event.getAction() == KeyEvent.ACTION_DOWN;
        boolean press = down && event.getRepeatCount() == 0 && !event.isCanceled();
        if (options != null) {
            boolean choose = press && acceptsOptions(menu) && input.fresh(event);
            // Some D-pads report both a key and a hat for the same press.
            if (PlayerInput.direction(key) && heldSticks.get(event.getDeviceId())) return true;
            if (choose && (KeyEvent.isGamepadButton(key)
                    || event.isFromSource(android.view.InputDevice.SOURCE_DPAD)))
                input.usedController(event.getDeviceId());
            if (optionKey(key, choose)) return true;
        }
        if (running && (key == KeyEvent.KEYCODE_BUTTON_THUMBR
                || key == KeyEvent.KEYCODE_BUTTON_THUMBL)) {
            if (!input.fresh(event)) return true;
            if (event.isCanceled()) clicks.cancelDevice(event.getDeviceId());
            else if (press || event.getAction() == KeyEvent.ACTION_UP) {
                if (press) input.usedController(event.getDeviceId());
                int action = clicks.event(event.getDeviceId(), key == KeyEvent.KEYCODE_BUTTON_THUMBR,
                        down, event.getEventTime());
                if (action == PlayerOptions.MENU) {
                    openOptions(false);
                } else if (action == PlayerOptions.LAYOUT) toggleLayout();
                else if (action == PlayerOptions.DEPTH) toggleDepth();
                else if (action == PlayerOptions.RATE) {
                    smooth = !smooth;
                    displayOptions.edit().putBoolean("smooth", smooth).apply();
                    primary.output(enhanced, smooth);
                    fullscreen(getWindow(), smooth);
                    Log.i(TAG, "output target " + (smooth ? 120 : 60));
                }
            }
            return true;
        }
        if (running && key == KeyEvent.KEYCODE_F6) {
            if (press) toggleDepth();
            return true;
        }
        // Leave Back, Home, volume and other system actions to Android.
        return (running && input.key(event)) || super.dispatchKeyEvent(event);
    }

    private void toggleDepth() {
        primary.cancelTouch();
        depth = !enhanced || !depth;
        displayOptions.edit().putBoolean("graphics.depth", depth).apply();
        if (!enhanced) toggleLayout();
        Log.i(TAG, depth ? "scene relief on" : "scene relief off");
    }

    void toggleLayout() {
        if (!running) return;
        enhanced = !enhanced;
        displayOptions.edit().putBoolean("adaptive", enhanced).apply();
        primary.output(enhanced, smooth);
        if (secondary != null) secondary.output(enhanced, false);
        Log.i(TAG, enhanced ? "adaptive layout" : "native layout");
    }

    boolean adaptive() { return primary.projects(); }

    @Override public boolean dispatchGenericMotionEvent(MotionEvent event) {
        int id = event.getDeviceId();
        if ((saves != null || options != null || heldSticks.get(id))
                && event.isFromSource(android.view.InputDevice.SOURCE_JOYSTICK)) {
            if (!input.fresh(event)) return true;
            input.menuAxes(event);
            float x = event.getAxisValue(MotionEvent.AXIS_HAT_X);
            float y = event.getAxisValue(MotionEvent.AXIS_HAT_Y);
            float sx = event.getAxisValue(MotionEvent.AXIS_X);
            float sy = event.getAxisValue(MotionEvent.AXIS_Y);
            if (Math.max(Math.abs(sx), Math.abs(sy)) > Math.max(Math.abs(x), Math.abs(y))) {
                x = sx;
                y = sy;
            }
            float size = Math.max(Math.abs(x), Math.abs(y));
            if (size < 0.35f || event.getActionMasked() == MotionEvent.ACTION_CANCEL) heldSticks.delete(id);
            else if (size > 0.55f && !heldSticks.get(id) && (options != null || saves != null)) {
                heldSticks.put(id, true);
                if (saves != null) saves.move(id, x, y);
                else if (acceptsOptions(menu) && !input.directionHeld(id)) {
                    input.usedController(id);
                    if (Math.abs(y) >= Math.abs(x)) moveOptions(y > 0 ? 1 : -1, 0);
                    else moveOptions(0, x > 0 ? 1 : -1);
                }
            }
            return true;
        }
        if (saves != null) return super.dispatchGenericMotionEvent(event);
        int previous = input.look();
        if (!running || !input.axes(event)) return super.dispatchGenericMotionEvent(event);
        if (depth && enhanced && previous != input.look()) primary.offer();
        return true;
    }

    // The main looper owns the views and their pending gestures. Remove only
    // the affected source, including when Android reuses a previous device ID.
    @Override public void onInputDeviceAdded(int id) { cancelDevice(id); }
    @Override public void onInputDeviceChanged(int id) {
        if (cancelDevice(id)) input.usedController(id);
    }
    @Override public void onInputDeviceRemoved(int id) {
        boolean playing = cancelDevice(id);
        if (id >= 0 && id == suspendedController) {
            suspendedController = -1;
            openOptions(true);
        } else if (playing && running && saves == null && realtime && diamond.inDungeon()) {
            openOptions(true);
        }
    }

    private boolean cancelDevice(int id) {
        int previous = input.look();
        if (diamond != null) diamond.cancelDevice(id);
        boolean playing = input.onInputDeviceRemoved(id);
        if (running && depth && enhanced && previous != input.look()) primary.offer();
        clicks.cancelDevice(id);
        heldSticks.delete(id);
        if (saves != null) saves.cancelDevice(id);
        if (menu != null) menu.cancelDevice(id);
        if (primary != null) primary.cancelDevice(id);
        if (secondary != null) secondary.cancelDevice(id);
        return playing;
    }

    @Override public void onDisplayAdded(int id) { refreshDisplay(); }
    @Override public void onDisplayChanged(int id) { refreshDisplay(); }
    @Override public void onDisplayRemoved(int id) { refreshDisplay(); }

    private void dropSecondary() {
        PlayerSurface panel = secondary;
        Presentation old = presentation;
        secondary = null;
        presentation = null;
        if (panel != null) panel.release();
        if (old != null) old.dismiss();
        primary.stack(true);
        if (saves != null) saves.layout(null);
        placeOptions();
    }

    private Display bottomDisplay() {
        Display host = primary.getDisplay();
        if (host == null || !Build.MODEL.toLowerCase(Locale.ROOT).contains("thor")) return null;
        Display candidate = null;
        for (Display d : displays.getDisplays(DisplayManager.DISPLAY_CATEGORY_PRESENTATION)) {
            if (!d.isValid() || d.getDisplayId() == host.getDisplayId()
                    || d.getState() != Display.STATE_ON) continue;
            // Do not pick a generic projector, monitor or capture destination.
            Display.Mode mode = d.getMode();
            int w = mode.getPhysicalWidth(), h = mode.getPhysicalHeight();
            if (Math.min(w,h) != 1080 || Math.max(w,h) != 1240
                    || (d.getFlags() & Display.FLAG_PRIVATE) != 0) continue;
            if (candidate != null) return null;
            candidate = d;
        }
        return candidate;
    }

    private void refreshDisplay() {
        if (!resumed || isFinishing()) return;
        Display target = bottomDisplay();
        if (presentation != null && presentation.isShowing() && target != null
                && presentation.getDisplay().getDisplayId() == target.getDisplayId()) return;
        dropSecondary();
        if (target == null) return;
        try {
            Presentation current = new Presentation(this, target,
                    android.R.style.Theme_Material_NoActionBar_Fullscreen);
            presentation = current;
            Window window = current.getWindow();
            window.setTitle("org.skyfoundation.player/Secondary");
            window.addFlags(WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE);
            secondary = new PlayerSurface(current.getContext(), this, true);
            secondary.output(enhanced, false);
            android.widget.FrameLayout root = new android.widget.FrameLayout(current.getContext());
            root.addView(secondary, -1, -1);
            current.setContentView(root);
            current.setOnDismissListener(ignored -> {
                if (current == presentation) dropSecondary();
            });
            current.show();
            window.setLayout(WindowManager.LayoutParams.MATCH_PARENT, WindowManager.LayoutParams.MATCH_PARENT);
            fullscreen(window, false);
        } catch (WindowManager.InvalidDisplayException | WindowManager.BadTokenException
                | SecurityException unavailable) {
            Log.w(TAG, "secondary unavailable");
            dropSecondary();
        }
    }

    // One session owns JNI. A retiring activity releases the handle before a
    // successor may open the same files, without joining a thread on the UI.
    private final class Engine extends Thread {
        private volatile boolean done;
        // Even generations are suspended. A quick pause/resume still ends the old epoch.
        private volatile long generation;
        private volatile long pausedAt;
        private volatile PlayerAudio output;
        private final long origin = System.nanoTime();
        private long serial;
        private long lastNotice;
        private final short[] samples = new short[2048];

        Engine() { super("SkyEngine"); }

        void activate(boolean active) {
            if (active != ((generation & 1) != 0)) {
                if (!active) pausedAt = System.nanoTime() - origin;
                long next = generation + 1;
                feed.reset(next);
                generation = next;
            }
            LockSupport.unpark(this);
            PlayerAudio audio = output;
            if (!active && audio != null) audio.suspend();
        }

        void shutdown() {
            done = true;
            LockSupport.unpark(this);
        }

        @Override public void run() {
            synchronized (SESSION) {
                try {
                    execute();
                } catch (RuntimeException | LinkageError error) {
                    fail("engine failure");
                }
            }
        }

        private void fail(String error) {
            Log.e(TAG, error);
            done = true;
            main.post(() -> {
                if (!isDestroyed() && !isFinishing()) finishAndRemoveTask();
            });
        }

        private void execute() {
            long handle = 0;
            boolean flushed = true;
            try {
                while (!done) {
                    long epoch = generation;
                    if ((epoch & 1) == 0) {
                        if (leavingGame && handle != 0) {
                            boolean safe = flushed && atMenu(handle) == 1;
                            visualHandle = 0;
                            close(handle);
                            handle = 0;
                            main.post(() -> {
                                if (done || isFinishing()) return;
                                if (safe) {
                                    showSaves();
                                    leavingGame = false;
                                    updateSession();
                                } else finishAndRemoveTask();
                            });
                            continue;
                        }
                        LockSupport.park();
                        continue;
                    }
                    if (handle == 0) {
                        System.loadLibrary("sky_player");
                        lastNotice = 0;
                        handle = openMenu(getFilesDir().getAbsolutePath(), audioProfile);
                        if (handle == 0) {
                            fail("open failed");
                            return;
                        }
                        visualHandle = handle;
                    }
                    if (done || generation != epoch) continue;
                    PlayerSaves browser = saves;
                    if (browser != null) {
                        // No guest steps, mixer, polling or periodic wakeups
                        // while displaying an unchanged menu.
                        if (!browser.process(handle)) LockSupport.park();
                        continue;
                    }
                    int profile = audioProfile;
                    if (audio(handle, profile) != 0) {
                        fail("audio profile rejected");
                        return;
                    }
                    try (PlayerAudio audio = new PlayerAudio(PlayerActivity.this, profile)) {
                        output = audio;
                        play(handle, epoch, audio);
                    } finally {
                        output = null;
                        long stop = generation != epoch ? pausedAt : System.nanoTime() - origin;
                        flushed = flush(handle, stop) == 0;
                        if (!flushed) Log.e(TAG, "flush failed");
                    }
                }
            } finally {
                visualHandle = 0;
                if (handle != 0) close(handle);
            }
        }

        private void play(long handle, long epoch, PlayerAudio audio) {
            // The options sheet always ends this epoch before publishing
            // another pace. A retiring step keeps its original preference.
            boolean live = realtime;
            boolean transferFailed = false;
            long start = System.nanoTime();
            long first = primaryPosts.get(), second = secondaryPosts.get();
            long subframes = phases.get();
            long lost = 0, peak = 0, batch = 0, extended = 0, moving = 0;
            int count = 0;
            while (!done && generation == epoch) {
                int plan = poll(handle, System.nanoTime() - origin);
                if (plan < 0) {
                    fail("clock failure");
                    return;
                }
                int due = plan & 3;
                if (due == 0) {
                    LockSupport.parkNanos(plan >>> 2);
                    continue;
                }
                if (due > 1) batch++;
                for (int step = 0; step < due; step++) {
                    if (done || generation != epoch) return;
                    PlayerFrame target = feed.writer();
                    PlayerLayout view = primary.requested();
                    int w = view == null ? 0 : view.surfaceWidth;
                    int h = view == null ? 0 : view.surfaceHeight;
                    int flags = view == null ? 0 : PlayerFrame.EXTEND | PlayerFrame.READ_WINDOWS;
                    if (view != null && depth) flags |= PlayerFrame.RELIEF;
                    // A detached, failed or not-yet-drawn second Surface
                    // must not take a native minimap off the main display.
                    PlayerSurface lower = secondary;
                    if (view != null && view.rows == 192 && lower != null
                            && lower.projects() && lower.showing()) flags |= PlayerFrame.LOWER_MAP;
                    long before = System.nanoTime();
                    int state = input.sample();
                    int keys = state & 4095;
                    boolean shortcuts = view != null || live;
                    if (shortcuts) {
                        keys |= diamond.sample(input.moves());
                        flags |= diamond.flags(keys, live);
                        if (live) flags |= input.motion();
                    }
                    if (done || generation != epoch) return;
                    int frames = frame(handle, keys, PlayerInput.x(state), PlayerInput.y(state),
                            w, h, flags | PlayerNotice.REQUEST, target.panels, samples, target.atlas, target.commands,
                            target.map, target.data);
                    if (frames < 0 || frames > samples.length / 2) {
                        fail("frame failed");
                        return;
                    }
                    if (done || generation != epoch) return;
                    audio.submit(samples, frames);
                    target.finish(epoch, ++serial, origin, w, h, true);
                    if (target.noticeRevision != lastNotice) {
                        lastNotice = target.noticeRevision;
                        int signal = target.noticeStatus;
                        main.post(() -> {
                            if (!done && generation == epoch && running && saves == null)
                                notice.show(signal);
                        });
                    }
                    if (shortcuts && !diamond.publish(handle)) {
                        fail("move overlay rejected");
                        return;
                    }
                    target.moveOverlay = view != null && diamond.reservesCorner();
                    // The published frame is recycled. Keep one immutable face for paused menus.
                    if (menuFont == null && target.data[42] != 0) menuFont = target.font.clone();
                    if ((flags & PlayerFrame.RELIEF) != 0 && PlayerFrame.supportsRelief(target.data[7])) {
                        try {
                            if (target.relief == null) target.relief = new int[PlayerFrame.RELIEF_CAPACITY];
                            boolean ok = target.finishRelief(relief(handle, target.relief));
                            if (!ok && !transferFailed)
                                Log.w(TAG, "Scene relief transfer failed");
                            transferFailed = !ok;
                        } catch (OutOfMemoryError unavailable) {
                            target.reliefWords = 0;
                            depth = false;
                            Log.w(TAG, "Insufficient memory for scene relief");
                        }
                    } else if (!depth) {
                        target.relief = null;
                    }
                    if (!feed.publish(target)) return;
                    primary.offer();
                    PlayerSurface other = secondary;
                    if (other != null) other.offer();
                    long now = System.nanoTime();
                    peak = Math.max(peak, now - before);
                    lost += target.data[3];
                    if (target.data[6] != 0) extended++;
                    if (target.moving()) moving++;
                    if (++count == 300) {
                        long a = primaryPosts.get(), b = secondaryPosts.get();
                        Log.i(TAG, "frames=300 elapsed_ns=" + (now - start)
                                + " primary_posts=" + (a - first) + " secondary_posts=" + (b - second)
                                + " peak_ns=" + peak + " batches=" + batch + " lost=" + lost
                                + " extended=" + extended + " moving=" + moving
                                + " intermediate=" + (phases.get() - subframes));
                        subframes = phases.get();
                        start = now;
                        first = a;
                        second = b;
                        count = 0;
                        lost = peak = batch = extended = moving = 0;
                    }
                }
            }
        }
    }
}
