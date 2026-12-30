package material3;

import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.ClipData;
import android.content.ClipDescription;
import android.content.ClipboardManager;
import android.content.ContentResolver;
import android.content.Context;
import android.content.Intent;
import android.content.res.Configuration;
import android.content.res.Resources;
import android.graphics.Color;
import android.graphics.PixelFormat;
import android.graphics.Rect;
import android.hardware.input.InputManager;
import android.icu.text.BreakIterator;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.provider.Settings;
import android.text.Editable;
import android.text.Selection;
import android.text.SpannableStringBuilder;
import android.view.InputDevice;
import android.view.KeyCharacterMap;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.SurfaceHolder;
import android.view.View;
import android.view.ViewGroup;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsAnimation;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.view.accessibility.AccessibilityManager;
import android.view.accessibility.AccessibilityNodeInfo;
import android.view.accessibility.AccessibilityNodeProvider;
import android.view.inputmethod.BaseInputConnection;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;
import android.window.BackEvent;
import android.window.OnBackAnimationCallback;
import android.window.OnBackInvokedCallback;
import android.window.OnBackInvokedDispatcher;
import dalvik.system.PathClassLoader;
import java.io.File;
import java.nio.FloatBuffer;
import java.util.ArrayDeque;
import java.util.Arrays;
import java.util.List;
import java.util.Queue;
import java.util.function.Consumer;

public final class Bridge extends View {
    private static final int DOWN = 0;
    private static final int MOVE = 1;
    private static final int UP = 2;
    private static final int CANCEL = 3;
    private static final int LEAVE = 4;

    private static final int LIGHT_STATUS_BAR =
            WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS;
    private static final int LIGHT_NAVIGATION_BAR =
            WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;

    private final Activity activity;
    private int lightBars;
    private final InputMethodManager keyboard;
    private final ClipboardManager clipboard;
    private final AccessibilityManager accessibility;
    private final InputManager input;
    private float density;

    private Editable text;
    private int inputType;
    private int options;
    private int edits;
    private int[] spans = {0, 0, -1, -1};
    private int accent;
    private boolean moving;
    private boolean wantsBack;
    private Object back;
    private final Queue<Runnable> waiting = new ArrayDeque<>();
    private final Runnable leave = () -> pointer(LEAVE, 0, 0, 0, 0, 0, 0);

    private static native void redraw();

    private static native void insets(float left, float top, float right, float bottom);

    private static native void configured(boolean dark, float fontScale, String locale);

    private static native void preferences(float motion, boolean revealsTyping, float readingTime,
            float reactionTime, boolean precisePointer);

    private static native void pointer(
            int action, int id, int tool, int buttons, float x, float y, float age);

    private static native void wheel(float x, float y, float dx, float dy);

    private static native void key(boolean pressed, int code, int meta, int plain, int typed);

    private static native void edited(int edits, String text, int[] spans);

    private static native void back(int phase, float progress, boolean left, float y);

    private static native void longClick(long element);

    private static native void hinges(float[] hinges);

    private static native void outline(
            float left, float top, float right, float bottom, float width, int color);

    public Bridge(Activity activity) {
        super(activity);
        this.activity = activity;
        keyboard = (InputMethodManager) activity.getSystemService(Context.INPUT_METHOD_SERVICE);
        clipboard = (ClipboardManager) activity.getSystemService(Context.CLIPBOARD_SERVICE);
        accessibility = (AccessibilityManager)
                activity.getSystemService(Context.ACCESSIBILITY_SERVICE);
        accessibility.addTouchExplorationStateChangeListener(enabled -> outline(null));
        input = (InputManager) activity.getSystemService(Context.INPUT_SERVICE);
        input.registerInputDeviceListener(new Devices(), null);
        setWillNotDraw(true);
        setFocusable(true);
        setFocusableInTouchMode(true);
        setDefaultFocusHighlightEnabled(false);

        Window window = activity.getWindow();
        window.setFormat(PixelFormat.RGBA_8888);
        window.takeInputQueue(null);
        if (activity instanceof SurfaceHolder.Callback2) {
            window.takeSurface(new Drawing((SurfaceHolder.Callback2) activity));
        }

        if (Build.VERSION.SDK_INT >= 30) {
            window.setDecorFitsSystemWindows(false);
            setWindowInsetsAnimationCallback(new KeyboardMotion());
        } else {
            setBars(0);
        }
        if (Build.VERSION.SDK_INT >= 28) {
            window.getAttributes().layoutInDisplayCutoutMode =
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
        }
        if (Build.VERSION.SDK_INT >= 29) {
            window.setNavigationBarContrastEnforced(false);
        }
        window.addFlags(WindowManager.LayoutParams.FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS);
        window.setStatusBarColor(Color.TRANSPARENT);
        window.setNavigationBarColor(Color.TRANSPARENT);
        window.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE);

        int match = ViewGroup.LayoutParams.MATCH_PARENT;
        activity.addContentView(this, new ViewGroup.LayoutParams(match, match));
        requestFocus();
        onConfigurationChanged(getResources().getConfiguration());
        readSettings();
        try {
            new Folds();
        } catch (ReflectiveOperationException | LinkageError e) {
            hinges(new float[0]);
        }
    }

    private final class Folds implements Consumer<Object> {
        private static final String LIBRARY = "androidx.window.extensions.";
        private static final int HINGE = 2;
        private static final int HALF_OPENED = 2;

        private final ClassLoader loader;

        Folds() throws ReflectiveOperationException {
            String[] files = activity.getApplicationInfo().sharedLibraryFiles;
            String paths = files == null ? "" : String.join(File.pathSeparator, files);
            loader = new PathClassLoader(paths, Bridge.class.getClassLoader());
            Object extensions = get("WindowExtensionsProvider", null, "getWindowExtensions");
            Object layout = get("WindowExtensions", extensions, "getWindowLayoutComponent");
            type("layout.WindowLayoutComponent")
                    .getMethod("addWindowLayoutInfoListener", Activity.class, Consumer.class)
                    .invoke(layout, activity, this);
        }

        private Class<?> type(String name) throws ReflectiveOperationException {
            return Class.forName(LIBRARY + name, true, loader);
        }

        private Object get(String type, Object object, String property)
                throws ReflectiveOperationException {
            return type(type).getMethod(property).invoke(object);
        }

        @Override
        public void accept(Object info) {
            try {
                List<?> features = (List<?>)
                        get("layout.WindowLayoutInfo", info, "getDisplayFeatures");
                FloatBuffer hinges = FloatBuffer.allocate(6 * features.size());
                for (Object feature : features) {
                    String type = "layout.FoldingFeature";
                    Rect bounds = (Rect) get(type, feature, "getBounds");
                    hinges.put(bounds.left / density).put(bounds.top / density);
                    hinges.put(bounds.right / density).put(bounds.bottom / density);
                    hinges.put(get(type, feature, "getType").equals(HINGE) ? 1 : 0);
                    hinges.put(get(type, feature, "getState").equals(HALF_OPENED) ? 1 : 0);
                }
                hinges(hinges.array());
            } catch (ReflectiveOperationException | ClassCastException e) {
                hinges(new float[0]);
            }
        }
    }

    private final class Drawing implements SurfaceHolder.Callback2 {
        private final SurfaceHolder.Callback2 activity;

        Drawing(SurfaceHolder.Callback2 activity) {
            this.activity = activity;
        }

        @Override
        public void surfaceCreated(SurfaceHolder holder) {
            activity.surfaceCreated(holder);
        }

        @Override
        public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {
            activity.surfaceChanged(holder, format, width, height);
        }

        @Override
        public void surfaceRedrawNeeded(SurfaceHolder holder) {
            activity.surfaceRedrawNeeded(holder);
        }

        @Override
        public void surfaceRedrawNeededAsync(SurfaceHolder holder, Runnable finished) {
            waiting.add(finished);
            activity.surfaceRedrawNeeded(holder);
            redraw();
        }

        @Override
        public void surfaceDestroyed(SurfaceHolder holder) {
            activity.surfaceDestroyed(holder);
            while (!waiting.isEmpty()) {
                drawn();
            }
        }
    }

    private void drawn() {
        Runnable finished = waiting.poll();
        if (finished != null) {
            finished.run();
        }
    }

    @Override
    protected void onConfigurationChanged(Configuration config) {
        density = getResources().getDisplayMetrics().density;
        int night = config.uiMode & Configuration.UI_MODE_NIGHT_MASK;
        boolean dark = night == Configuration.UI_MODE_NIGHT_YES;
        configured(dark, config.fontScale, config.getLocales().get(0).toLanguageTag());
    }

    @Override
    public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (focused) {
            readSettings();
            if (Build.VERSION.SDK_INT >= 30) {
                resendLightBars();
            }
        }
    }

    private void readSettings() {
        ContentResolver settings = activity.getContentResolver();
        float motion =
                Settings.Global.getFloat(settings, Settings.Global.ANIMATOR_DURATION_SCALE, 1);
        int reveals = Settings.System.getInt(settings, Settings.System.TEXT_SHOW_PASSWORD, 1);
        int reading = 0;
        int reaction = 0;
        if (Build.VERSION.SDK_INT >= 29) {
            reading = accessibility.getRecommendedTimeoutMillis(0,
                    AccessibilityManager.FLAG_CONTENT_ICONS
                            | AccessibilityManager.FLAG_CONTENT_TEXT);
            reaction = accessibility.getRecommendedTimeoutMillis(
                    0, AccessibilityManager.FLAG_CONTENT_CONTROLS);
        } else if (accessibility.isTouchExplorationEnabled()) {
            reaction = Integer.MAX_VALUE;
        }
        preferences(
                motion, reveals != 0, reading / 1000f, reaction / 1000f, hasPrecisePointer());
    }

    private boolean hasPrecisePointer() {
        boolean keyboard = false;
        boolean mouse = false;
        for (int id : input.getInputDeviceIds()) {
            InputDevice device = input.getInputDevice(id);
            if (device == null || device.isVirtual()) {
                continue;
            }
            keyboard |= device.supportsSource(InputDevice.SOURCE_KEYBOARD)
                    && device.getKeyboardType() == InputDevice.KEYBOARD_TYPE_ALPHABETIC;
            mouse |= device.supportsSource(InputDevice.SOURCE_MOUSE)
                    && !device.supportsSource(InputDevice.SOURCE_STYLUS);
        }
        return keyboard && mouse;
    }

    private final class Devices implements InputManager.InputDeviceListener {
        @Override
        public void onInputDeviceAdded(int id) {
            readSettings();
        }

        @Override
        public void onInputDeviceRemoved(int id) {
            readSettings();
        }

        @Override
        public void onInputDeviceChanged(int id) {
            readSettings();
        }
    }

    @Override
    public WindowInsets onApplyWindowInsets(WindowInsets insets) {
        if (!moving) {
            report(insets);
        }
        return insets;
    }

    private void report(WindowInsets insets) {
        if (Build.VERSION.SDK_INT >= 30) {
            int types = WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout()
                    | WindowInsets.Type.ime();
            android.graphics.Insets i = insets.getInsets(types);
            insets(i.left / density, i.top / density, i.right / density, i.bottom / density);
        } else {
            insets(insets.getSystemWindowInsetLeft() / density,
                    insets.getSystemWindowInsetTop() / density,
                    insets.getSystemWindowInsetRight() / density,
                    insets.getSystemWindowInsetBottom() / density);
        }
    }

    private final class KeyboardMotion extends WindowInsetsAnimation.Callback {
        KeyboardMotion() {
            super(DISPATCH_MODE_STOP);
        }

        @Override
        public void onPrepare(WindowInsetsAnimation animation) {
            moving |= (animation.getTypeMask() & WindowInsets.Type.ime()) != 0;
        }

        @Override
        public WindowInsets onProgress(WindowInsets insets, List<WindowInsetsAnimation> running) {
            report(insets);
            return insets;
        }

        @Override
        public void onEnd(WindowInsetsAnimation animation) {
            if ((animation.getTypeMask() & WindowInsets.Type.ime()) != 0) {
                moving = false;
                requestApplyInsets();
            }
        }
    }

    public void setDark(boolean status, boolean navigation) {
        if (Build.VERSION.SDK_INT >= 30) {
            lightBars = (status ? 0 : LIGHT_STATUS_BAR) | (navigation ? 0 : LIGHT_NAVIGATION_BAR);
            setLightBars(lightBars);
        } else {
            setBars((status ? 0 : SYSTEM_UI_FLAG_LIGHT_STATUS_BAR)
                    | (navigation ? 0 : SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR));
        }
    }

    private void setLightBars(int light) {
        WindowInsetsController bars = activity.getWindow().getInsetsController();
        if (bars != null) {
            bars.setSystemBarsAppearance(light, LIGHT_STATUS_BAR | LIGHT_NAVIGATION_BAR);
        }
    }

    private void resendLightBars() {
        setLightBars(0);
        setLightBars(lightBars);
    }

    private void setBars(int flags) {
        activity.getWindow().getDecorView().setSystemUiVisibility(flags
                | SYSTEM_UI_FLAG_LAYOUT_STABLE | SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                | SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
    }

    public int[] colors(String names) {
        Resources resources = getResources();
        return Arrays.stream(names.split(" ")).mapToInt(name -> {
            int id = resources.getIdentifier(name, "color", "android");
            return id == 0 ? 0 : resources.getColor(id, activity.getTheme());
        }).toArray();
    }

    public static int[] words(String text) {
        BreakIterator words = BreakIterator.getWordInstance();
        words.setText(text);
        int[] places = new int[text.length() + 1];
        int count = 0;
        for (int at = words.first(); at != BreakIterator.DONE; at = words.next()) {
            places[count++] = at;
        }
        return Arrays.copyOf(places, count);
    }

    private void send(MotionEvent event, int action, int index, float x, float y, long millis) {
        int tool = event.getToolType(index);
        int id = tool == MotionEvent.TOOL_TYPE_MOUSE ? 0 : event.getPointerId(index) + 1;
        float age = (System.nanoTime() - millis * 1_000_000) / 1e9f;
        pointer(action, id, tool, event.getButtonState(), x / density, y / density, age);
    }

    private boolean send(MotionEvent event, int action, int index) {
        send(event, action, index, event.getX(index), event.getY(index), event.getEventTime());
        return true;
    }

    private boolean sendAll(MotionEvent event, int action) {
        for (int past = 0; past < event.getHistorySize(); past++) {
            long millis = event.getHistoricalEventTime(past);
            for (int i = 0; i < event.getPointerCount(); i++) {
                float x = event.getHistoricalX(i, past);
                send(event, action, i, x, event.getHistoricalY(i, past), millis);
            }
        }
        for (int i = 0; i < event.getPointerCount(); i++) {
            send(event, action, i);
        }
        return true;
    }

    @Override
    public boolean onTouchEvent(MotionEvent event) {
        removeCallbacks(leave);
        switch (event.getActionMasked()) {
            case MotionEvent.ACTION_DOWN:
            case MotionEvent.ACTION_POINTER_DOWN:
                return send(event, DOWN, event.getActionIndex());
            case MotionEvent.ACTION_MOVE:
                return sendAll(event, MOVE);
            case MotionEvent.ACTION_UP:
            case MotionEvent.ACTION_POINTER_UP:
                return send(event, UP, event.getActionIndex());
            case MotionEvent.ACTION_CANCEL:
                return sendAll(event, CANCEL);
            default:
                return super.onTouchEvent(event);
        }
    }

    @Override
    public boolean onHoverEvent(MotionEvent event) {
        removeCallbacks(leave);
        if (event.getToolType(0) == MotionEvent.TOOL_TYPE_FINGER) {
            return false;
        }
        if (event.getActionMasked() == MotionEvent.ACTION_HOVER_EXIT) {
            postDelayed(leave, 20);
            return true;
        }
        return send(event, MOVE, 0);
    }

    @Override
    public boolean onGenericMotionEvent(MotionEvent event) {
        if (event.getActionMasked() != MotionEvent.ACTION_SCROLL) {
            return super.onGenericMotionEvent(event);
        }
        wheel(event.getX() / density, event.getY() / density,
                event.getAxisValue(MotionEvent.AXIS_HSCROLL),
                event.getAxisValue(MotionEvent.AXIS_VSCROLL));
        return true;
    }

    public void setBack(boolean wanted) {
        wantsBack = wanted;
        if (Build.VERSION.SDK_INT < 33 || wanted == (back != null)) {
            return;
        }
        OnBackInvokedDispatcher dispatcher = activity.getOnBackInvokedDispatcher();
        if (wanted) {
            OnBackInvokedCallback callback =
                    Build.VERSION.SDK_INT >= 34 ? new BackMotion() : () -> back(2, 0, true, 0);
            dispatcher.registerOnBackInvokedCallback(
                    OnBackInvokedDispatcher.PRIORITY_DEFAULT, callback);
            back = callback;
        } else {
            dispatcher.unregisterOnBackInvokedCallback((OnBackInvokedCallback) back);
            back = null;
        }
    }

    private final class BackMotion implements OnBackAnimationCallback {
        @Override
        public void onBackStarted(BackEvent event) {
            onBackProgressed(event);
        }

        @Override
        public void onBackProgressed(BackEvent event) {
            boolean left = event.getSwipeEdge() == BackEvent.EDGE_LEFT;
            back(0, event.getProgress(), left, event.getTouchY() / density);
        }

        @Override
        public void onBackCancelled() {
            back(1, 0, true, 0);
        }

        @Override
        public void onBackInvoked() {
            back(2, 0, true, 0);
        }
    }

    public boolean open(String url) {
        try {
            activity.startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(url)));
            return true;
        } catch (ActivityNotFoundException | SecurityException e) {
            return false;
        }
    }

    public void copy(String text) {
        clipboard.setPrimaryClip(ClipData.newPlainText(null, text));
    }

    public boolean canPaste() {
        ClipDescription clip = clipboard.getPrimaryClipDescription();
        return clip != null && clip.hasMimeType("text/*");
    }

    public String paste() {
        ClipData clip = clipboard.getPrimaryClip();
        if (clip == null || clip.getItemCount() == 0) {
            return null;
        }
        return clip.getItemAt(0).coerceToText(activity).toString();
    }

    @Override
    public AccessibilityNodeProvider getAccessibilityNodeProvider() {
        AccessibilityNodeProvider nodes = super.getAccessibilityNodeProvider();
        return nodes == null ? null : new Nodes(nodes);
    }

    private final class Nodes extends AccessibilityNodeProvider {
        private static final String SEPARATOR = "\u001f";

        private final AccessibilityNodeProvider nodes;

        Nodes(AccessibilityNodeProvider nodes) {
            this.nodes = nodes;
        }

        private String[] parts(AccessibilityNodeInfo node) {
            CharSequence label = node == null ? null : node.getContentDescription();
            return label == null ? new String[0] : label.toString().split(SEPARATOR, 3);
        }

        private AccessibilityNodeInfo withLongClick(AccessibilityNodeInfo node) {
            String[] parts = parts(node);
            if (parts.length == 3) {
                String name = parts[2].isEmpty() ? null : parts[2];
                node.setContentDescription(parts[0]);
                node.setLongClickable(true);
                node.addAction(new AccessibilityNodeInfo.AccessibilityAction(
                        AccessibilityNodeInfo.ACTION_LONG_CLICK, name));
            }
            return node;
        }

        @Override
        public AccessibilityNodeInfo createAccessibilityNodeInfo(int id) {
            return withLongClick(nodes.createAccessibilityNodeInfo(id));
        }

        @Override
        public AccessibilityNodeInfo findFocus(int type) {
            return withLongClick(nodes.findFocus(type));
        }

        @Override
        public boolean performAction(int id, int action, Bundle arguments) {
            if (action == AccessibilityNodeInfo.ACTION_LONG_CLICK) {
                String[] parts = parts(nodes.createAccessibilityNodeInfo(id));
                if (parts.length == 3) {
                    longClick(Long.parseLong(parts[1]));
                }
                return parts.length == 3;
            }
            boolean done = nodes.performAction(id, action, arguments);
            if (done && action == AccessibilityNodeInfo.ACTION_ACCESSIBILITY_FOCUS) {
                outline(nodes.createAccessibilityNodeInfo(id));
            } else if (done && action == AccessibilityNodeInfo.ACTION_CLEAR_ACCESSIBILITY_FOCUS) {
                outline(null);
            }
            return done;
        }
    }

    private void outline(AccessibilityNodeInfo node) {
        if (node == null) {
            outline(0, 0, 0, 0, 0, 0);
            return;
        }
        Rect bounds = new Rect();
        node.getBoundsInScreen(bounds);
        int[] origin = new int[2];
        getLocationOnScreen(origin);
        bounds.offset(-origin[0], -origin[1]);
        float width = 4;
        int color = 0xbf39b500;
        if (Build.VERSION.SDK_INT >= 31) {
            width = accessibility.getAccessibilityFocusStrokeWidth() / density;
            color = accessibility.getAccessibilityFocusColor();
        }
        outline(bounds.left / density, bounds.top / density, bounds.right / density,
                bounds.bottom / density, width, color);
    }

    @Override
    public boolean onKeyDown(int code, KeyEvent event) {
        return send(event) || super.onKeyDown(code, event);
    }

    @Override
    public boolean onKeyUp(int code, KeyEvent event) {
        return send(event) || super.onKeyUp(code, event);
    }

    private boolean send(KeyEvent event) {
        int code = event.getKeyCode();
        boolean pressed = event.getAction() == KeyEvent.ACTION_DOWN;
        if (code == KeyEvent.KEYCODE_BACK && wantsBack) {
            if (!pressed && !event.isCanceled()) {
                back(2, 0, true, 0);
            }
            return true;
        }
        if (event.isSystem()) {
            return false;
        }
        int typed = pressed ? event.getUnicodeChar() : 0;
        if ((typed & KeyCharacterMap.COMBINING_ACCENT) != 0) {
            accent = typed & KeyCharacterMap.COMBINING_ACCENT_MASK;
            typed = 0;
        } else if (accent != 0 && typed != 0) {
            int combined = KeyCharacterMap.getDeadChar(accent, typed);
            typed = combined == 0 ? typed : combined;
            accent = 0;
        }
        int meta = event.getMetaState() & ~KeyEvent.META_SYM_ON
                | (event.getRepeatCount() > 0 ? KeyEvent.META_SYM_ON : 0);
        key(pressed, code, meta, event.getUnicodeChar(0), typed);
        return true;
    }

    public void edit(int seen, String content, int start, int end, int type, int options) {
        if (text != null && seen != edits) {
            return;
        }
        boolean opened = text == null;
        boolean replaced = opened || !text.toString().equals(content);
        if (replaced) {
            text = new SpannableStringBuilder(content);
        }
        Selection.setSelection(text, start, end);
        boolean restart = replaced || type != inputType || options != this.options;
        inputType = type;
        this.options = options;
        spans = spans();
        if (restart) {
            keyboard.restartInput(this);
        } else {
            keyboard.updateSelection(this, spans[0], spans[1], spans[2], spans[3]);
        }
        if (opened) {
            show();
        }
    }

    public void show() {
        if (text != null) {
            requestFocus();
            keyboard.showSoftInput(this, 0);
        }
    }

    public void done() {
        text = null;
        keyboard.hideSoftInputFromWindow(getWindowToken(), 0);
        keyboard.restartInput(this);
    }

    private int[] spans() {
        return new int[] {
            Selection.getSelectionStart(text), Selection.getSelectionEnd(text),
            BaseInputConnection.getComposingSpanStart(text),
            BaseInputConnection.getComposingSpanEnd(text),
        };
    }

    @Override
    public boolean onCheckIsTextEditor() {
        return text != null;
    }

    @Override
    public InputConnection onCreateInputConnection(EditorInfo info) {
        if (text == null) {
            return null;
        }
        info.inputType = inputType;
        info.imeOptions = options | EditorInfo.IME_FLAG_NO_FULLSCREEN;
        info.initialSelStart = Selection.getSelectionStart(text);
        info.initialSelEnd = Selection.getSelectionEnd(text);
        if (Build.VERSION.SDK_INT >= 30) {
            info.setInitialSurroundingText(text);
        }
        return new Connection(text);
    }

    private final class Connection extends BaseInputConnection {
        private final Editable content;
        private String known;
        private int depth;

        Connection(Editable content) {
            super(Bridge.this, true);
            this.content = content;
            known = content.toString();
        }

        @Override
        public Editable getEditable() {
            return content;
        }

        @Override
        public boolean beginBatchEdit() {
            depth++;
            return true;
        }

        @Override
        public boolean endBatchEdit() {
            if (depth > 0 && --depth == 0) {
                report();
            }
            return depth > 0;
        }

        @Override
        public boolean setSelection(int start, int end) {
            boolean done = super.setSelection(start, end);
            if (depth == 0) {
                report();
            }
            return done;
        }

        private void report() {
            if (content != text) {
                return;
            }
            int[] now = spans();
            String string = content.toString();
            if (string.equals(known) && Arrays.equals(now, spans)) {
                return;
            }
            known = string;
            spans = now;
            edits++;
            edited(edits, string, now);
            keyboard.updateSelection(Bridge.this, now[0], now[1], now[2], now[3]);
        }

        @Override
        public boolean performEditorAction(int action) {
            if (action == EditorInfo.IME_ACTION_DONE) {
                keyboard.hideSoftInputFromWindow(getWindowToken(), 0);
            }
            key(true, KeyEvent.KEYCODE_ENTER, 0, '\n', '\n');
            key(false, KeyEvent.KEYCODE_ENTER, 0, '\n', 0);
            return true;
        }

        @Override
        public boolean sendKeyEvent(KeyEvent event) {
            return send(event) || super.sendKeyEvent(event);
        }
    }
}
