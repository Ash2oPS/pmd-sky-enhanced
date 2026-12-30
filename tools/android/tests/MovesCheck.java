package org.skyfoundation.player;

import static org.junit.Assert.*;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.os.SystemClock;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.SurfaceHolder;
import java.awt.image.BufferedImage;
import java.lang.reflect.Proxy;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.util.Comparator;
import javax.imageio.ImageIO;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.RuntimeEnvironment;
import org.robolectric.annotation.Config;
import org.robolectric.annotation.GraphicsMode;
import org.robolectric.shadows.ShadowSystemClock;
import org.robolectric.util.ReflectionHelpers;

/** Fresh player, actual controller and presenter. No activity, window, speaker or personal storage. */
@RunWith(RobolectricTestRunner.class)
@Config(manifest = Config.NONE, sdk = 35, qualifiers = "w1920dp-h1080dp-mdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
public final class MovesCheck {
    private static final int W = 1920, H = 1080;
    private static final int AT = 38380;
    private final Path output = Path.of(System.getProperty("sky.destination"));
    private final PlayerFrame f = new PlayerFrame();
    private final short[] sound = new short[2048];
    private final PlayerLayout layout = new PlayerLayout(W,H,false);
    private final PlayerInput pad = new PlayerInput();
    private PlayerMoves view;
    private long id;
    private int step;
    private boolean realtime, nativePanels;

    // Replay through the real scheduler. Only the last scene needs a
    // presentation, the earlier frames still execute normal native drawing.
    private void advance(int keys, int x, int y) {
        step++;
        final long period = 560190000000000L, rate = 33513982L;
        long now = step * (period / rate) + (step * (period % rate) + rate - 1) / rate;
        int plan = PlayerActivity.poll(id, now);
        assertTrue("reservation at " + step, plan >= 0 && (plan & 3) == 1);
        boolean probe = step >= AT;
        boolean adaptive = probe && !nativePanels;
        int flags = adaptive ? PlayerFrame.EXTEND | PlayerFrame.READ_WINDOWS
                | PlayerFrame.LOWER_MAP | PlayerFrame.RELIEF : 0;
        boolean shortcuts = adaptive || realtime;
        if (shortcuts) flags |= view.flags(keys, realtime);
        f.recycle();
        int n = PlayerActivity.frame(id,keys,x,y,adaptive ? W : 0,adaptive ? H : 0,flags,
                f.panels,sound,f.atlas,f.commands,f.map,f.data);
        assertTrue("native step " + step + " status " + n, n >= 0 && n <= sound.length/2);
        if (!probe) return;
        f.finish(1,step,0,adaptive ? W : 0,adaptive ? H : 0);
        if (adaptive) {
            if (f.relief == null) f.relief = new int[PlayerFrame.RELIEF_CAPACITY];
            assertTrue(f.finishRelief(PlayerActivity.relief(id, f.relief)));
        } else {
            assertEquals(0, f.data[6]);
            assertEquals(PlayerFrame.ORIGINAL, f.data[7]);
            assertEquals(0, f.reliefWords);
        }
        if (shortcuts) {
            assertTrue(view.publish(id));
            assertEquals("dungeon status at " + step, realtime, view.inDungeon());
        }
        f.moveOverlay = adaptive && view.reservesCorner();
    }

    private void next() {
        int state = pad.sample();
        advance((state & 4095) | view.sample(pad.moves()), -1, -1);
    }

    private void button(int code, boolean down) {
        assertTrue(pad.key(new KeyEvent(down ? KeyEvent.ACTION_DOWN : KeyEvent.ACTION_UP, code)));
    }

    private void touch(int x, int y, int endX, int endY) {
        long t = SystemClock.uptimeMillis();
        MotionEvent down = MotionEvent.obtain(t,t,MotionEvent.ACTION_DOWN,x,y,0);
        MotionEvent up = MotionEvent.obtain(t,t+2,MotionEvent.ACTION_UP,endX,endY,0);
        assertTrue(view.onTouchEvent(down));
        assertTrue(view.onTouchEvent(up));
        down.recycle();
        up.recycle();
    }

    private int mode() {
        int result = PlayerActivity.moves(id, new int[0], 0);
        assertTrue(result>=0);
        return result & 7;
    }

    private BufferedImage shot(String name, Bitmap bitmap) throws Exception {
        int w = bitmap.getWidth(), h = bitmap.getHeight();
        int[] words = new int[w*h];
        bitmap.getPixels(words,0,w,0,0,w,h);
        BufferedImage copy = new BufferedImage(w,h,BufferedImage.TYPE_INT_ARGB);
        copy.setRGB(0,0,w,h,words,0,w);
        try (var stream = Files.newOutputStream(output.resolve(name+".png"),StandardOpenOption.CREATE_NEW)) {
            assertTrue(ImageIO.write(copy,"png",stream));
        }
        return copy;
    }

    private Bitmap layer(String label) throws Exception {
        Bitmap bitmap=Bitmap.createBitmap(W,H,Bitmap.Config.ARGB_8888);
        view.drawStep(new Canvas(bitmap),SystemClock.uptimeMillis()+200);
        shot(label,bitmap);
        return bitmap;
    }

    private void transition(boolean opening) {
        Bitmap frame = Bitmap.createBitmap(W,H,Bitmap.Config.ARGB_8888);
        Canvas canvas = new Canvas(frame);
        long start = ReflectionHelpers.getField(view, "changed");
        int elapsed = opening ? 95 : 85;
        int previous = opening ? -1 : 256;
        for (int dt : new int[]{0, elapsed/2, elapsed}) {
            frame.eraseColor(0);
            view.drawStep(canvas, start + dt);
            // Inside the trigger in all three positions, including the slide.
            int alpha = frame.getPixel(1464,792) >>> 24;
            assertTrue(opening ? alpha > previous : alpha < previous);
            previous = alpha;
        }
        assertEquals(opening ? 255 : 0,previous);
        frame.recycle();
        ShadowSystemClock.advanceBy(java.time.Duration.ofMillis(elapsed));
    }

    private void canvasShot(String name, PlayerLayout placement, boolean adaptive) throws Exception {
        Bitmap screen=Bitmap.createBitmap(placement.surfaceWidth, placement.surfaceHeight,
                Bitmap.Config.ARGB_8888);
        Canvas canvas=new Canvas(screen);
        SurfaceHolder holder = (SurfaceHolder) Proxy.newProxyInstance(
                SurfaceHolder.class.getClassLoader(), new Class<?>[]{SurfaceHolder.class},(p,m,a)-> {
                    switch (m.getName()) {
                        case "lockHardwareCanvas": return canvas;
                        case "unlockCanvasAndPost": assertSame(canvas,a[0]); return null;
                        default: throw new AssertionError(m.getName());
                    }
                });
        PlayerBlitter flat = new PlayerBlitter(new PlayerCanvas(holder));
        assertEquals(1,flat.draw(f,placement,adaptive,false,f.due));
        int safe = 0;
        if (!adaptive) {
            // Preserve the full command text on the upper DS panel and
            // the encounter on the lower half of a stacked presentation.
            safe = placement.left + (placement.rows == 192 ? 4 * placement.width / 5 : placement.width);
        }
        int bottom = placement.top + placement.height;
        int[] before = new int[safe * bottom];
        if (safe > 0) screen.getPixels(before,0,safe,0,0,safe,bottom);
        view.drawStep(canvas,SystemClock.uptimeMillis()+200);
        if (safe > 0) {
            int[] after = new int[before.length];
            screen.getPixels(after,0,safe,0,0,safe,bottom);
            assertEquals("move panel covered the scene", -1, java.util.Arrays.mismatch(before,after));
        }
        shot(name,screen);
        screen.recycle();
    }

    private void tacticalPause() throws Exception {
        realtime = true;
        int count = 0;
        int[][] empty = {{1458,906}, {1331,858}, {911,957}, {665,429}, {1150,790}};
        // The native path has no projection metadata. Check the main panel
        // alone, both panels stacked, and a single lower-sized surface.
        for (PlayerLayout placement : new PlayerLayout[]{layout, new PlayerLayout(W,H,true),
                new PlayerLayout(1240,H,true), new PlayerLayout(960,540,true), layout}) {
            nativePanels = count < 4;
            int w = placement.surfaceWidth, h = placement.surfaceHeight;
            view.layout(0,0,w,h);
            view.place(nativePanels ? placement : null);
            button(KeyEvent.KEYCODE_BUTTON_R2,true);
            next();
            assertEquals(2,mode());
            // Hold far longer than the idle interval. The leader, move list,
            // and opponent must not be retired while deciding.
            for (int j=0;j<180;j++) {
                next();
                assertEquals("tactical pause at " + step, 2, mode());
            }
            ShadowSystemClock.advanceBy(java.time.Duration.ofMillis(200));
            canvasShot("live-" + count,placement,!nativePanels);
            int x = empty[count][0], y = empty[count][1];
            touch(x,y,x,y);
            next();
            assertEquals("empty slot must not become a regular action",4,mode());
            button(KeyEvent.KEYCODE_BUTTON_R2,false);
            next();
            assertEquals(0,mode());
            ShadowSystemClock.advanceBy(java.time.Duration.ofMillis(100));
            count++;
        }
        // A live DS shortcut is opt-in. The native classic path drops the
        // overlay and forgets the live context even before another R2 edge.
        nativePanels = true;
        realtime = false;
        view.reset();
        next();
        assertFalse(view.inDungeon());
        assertEquals(0,PlayerActivity.moves(id,new int[0],0));
        nativePanels = false;
        next();
        System.out.println("PASS tactical pause, 4 DS placements and adaptive, 900 decision steps");
    }

    private boolean battleLog() {
        for (int i=0;i<f.data[19];i++) {
            int p = PlayerFrame.HEADER + i * PlayerFrame.WINDOW;
            if (f.data[p+2] == 13 && f.data[p+4] == 8 && f.data[p+5] == 128
                    && f.data[p+6] == 240 && f.data[p+7] == 56) return true;
        }
        return false;
    }

    private void compareIdle() {
        button(KeyEvent.KEYCODE_BUTTON_R2,false);
        realtime = nativePanels = false;
        view.place(null);
        // Let the move and the passive journal finish. Confirm the party
        // really has control before comparing the same idle input.
        for (int i=0;i<960;i++) next();
        button(KeyEvent.KEYCODE_BUTTON_R2,true);
        next();
        assertEquals(2,mode());
        button(KeyEvent.KEYCODE_BUTTON_R2,false);
        next();
        for (int i=0;i<180;i++) {
            next();
            assertFalse("combat advanced in turn mode",battleLog());
        }
        realtime = nativePanels = true;
        view.place(layout);
        int start = step;
        for (int i=0;i<60;i++) next();
        // Resume transcript observation without interrupting the DS clock.
        nativePanels = false;
        view.place(null);
        while (!battleLog() && step - start < 720) next();
        assertTrue("no new combat log after releasing the stick",battleLog());
        System.out.println("PASS 180 idle turn-based steps, fresh live combat log after " + (step-start));
    }

    private static final class Relief implements PlayerTarget {
        final Bitmap log=Bitmap.createBitmap(W,H,Bitmap.Config.ARGB_8888);
        public void resize(int width, int height) { assertEquals(W,width); assertEquals(H,height); }
        public void upload(int[] pixels,int w,int h) { fail("unexpected flat projection"); }
        public void draw(int[] q,int n,int phase,boolean mix) { fail("unexpected flat submission"); }
        public boolean relief(int[] words,int used,int phase,boolean fresh,int[] overlay,
                               int count,PlayerCamera camera) {
            assertTrue(used >= PlayerFrame.RELIEF_QUADS);
            assertEquals(1, count);
            assertEquals(240, overlay[2]);
            assertEquals(56, overlay[3]);
            assertTrue(overlay[6]+overlay[8] <= 1000);
            Bitmap texture=Bitmap.createBitmap(words,used-PlayerFrame.PANEL,256,256,192,
                    Bitmap.Config.ARGB_8888);
            Canvas target=new Canvas(log);
            android.graphics.Paint ink=new android.graphics.Paint(0);
            ink.setFilterBitmap(false);
            target.drawBitmap(texture,
                    new android.graphics.Rect(overlay[0],overlay[1],overlay[0]+overlay[2],overlay[1]+overlay[3]),
                    new android.graphics.Rect(overlay[6],overlay[7],overlay[6]+overlay[8],overlay[7]+overlay[9]),ink);
            texture.recycle();
            return true;
        }
    }

    private void capture() throws Exception {
        System.out.println("stage " + f.data[7] + " readable " + f.data[17] + " layers "
                + f.data[41] + " windows " + f.data[19] + " translucent " + f.data[45]);
        canvasShot("adaptive",layout,true);
        Relief target = new Relief();
        PlayerBlitter relief = new PlayerBlitter(target);
        assertEquals(1,relief.draw(f,layout,true,false,f.due));
        view.drawStep(new Canvas(target.log),SystemClock.uptimeMillis()+200);
        shot("surface",target.log);
        target.log.recycle();
        Bitmap overlay=layer("overlay");
        int[] pixels = new int[W*H];
        overlay.getPixels(pixels,0,W,0,0,W,H);
        for (int y=0;y<H;y++) for (int x=0;x<W;x++) {
            if ((x<1000 || y<540) && pixels[y*W+x]!=0)
                fail("ink outside the move panel");
        }
        ByteBuffer data=ByteBuffer.allocate(f.reliefWords*4).order(ByteOrder.LITTLE_ENDIAN);
        data.asIntBuffer().put(f.relief,0,f.reliefWords);
        Files.write(output.resolve("scene.pkt"),data.array(),StandardOpenOption.CREATE_NEW);
        String approved=System.getProperty("sky.approved");
        if (approved!=null) {
            BufferedImage reference=ImageIO.read(Path.of(approved,"sans-viseur.png").toFile());
            BufferedImage scene=ImageIO.read(Path.of(System.getProperty("sky.scene")).toFile());
            assertEquals(W,reference.getWidth());
            assertEquals(H,reference.getHeight());
            assertEquals(W/2,scene.getWidth());
            assertEquals(H/2,scene.getHeight());
            Bitmap background=Bitmap.createBitmap(scene.getRGB(0,0,W/2,H/2,null,0,W/2),W/2,H/2,
                    Bitmap.Config.ARGB_8888);
            Bitmap full=Bitmap.createBitmap(W,H,Bitmap.Config.ARGB_8888);
            Canvas c=new Canvas(full);
            android.graphics.Paint ink=new android.graphics.Paint(0);
            ink.setFilterBitmap(false);
            c.drawBitmap(background,null,new android.graphics.Rect(0,0,W,H),ink);
            view.drawStep(c,SystemClock.uptimeMillis()+200);
            BufferedImage actual=shot("matched-scene",full);
            BufferedImage pair=new BufferedImage(2*W,H,BufferedImage.TYPE_INT_ARGB);
            var g=pair.createGraphics();
            g.drawImage(reference,0,0,null);
            g.drawImage(actual,W,0,null);
            g.dispose();
            assertTrue(ImageIO.write(pair,"png",output.resolve("comparison.png").toFile()));
            int bad=0,max=0,outside=0;
            for(int y=0;y<H;y++) for(int x=0;x<W;x++){
                int a=actual.getRGB(x,y),b=reference.getRGB(x,y);
                if (a!=b && (pixels[y*W+x]>>>24)==0) outside++;
                int d=0;
                for(int bit=0;bit<24;bit+=8) d=Math.max(d,Math.abs((a>>bit&255)-(b>>bit&255)));
                max=Math.max(max,d);
                if (d>3) bad++;
            }
            System.out.println("comparison over 3="+bad+" maximum="+max+" outside="+outside);
            assertEquals(0, outside);
            assertEquals(0, bad);
            background.recycle();
            full.recycle();
        }
        overlay.recycle();
    }

    private void run() throws Exception {
        DisplaysHostCheck.Replay inputs = new DisplaysHostCheck.Replay(
                Path.of(System.getProperty("sky.commands")),null,AT);
        view=new PlayerMoves(RuntimeEnvironment.getApplication());
        view.layout(0,0,W,H);
        assertTrue(PlayerActivity.poll(id,0)>0);
        for(int i=1;i<=AT;i++) {
            advance(inputs.keys[i],inputs.x[i],inputs.y[i]);
            if (i%5000==0) System.out.println("replay "+i);
        }
        next();
        System.out.println("idle mode="+mode()+" at "+step);
        button(KeyEvent.KEYCODE_BUTTON_R2,true);
        next();
        System.out.println("R2 mode="+mode()+" at "+step);
        assertEquals(2,mode());
        capture();
        transition(true);
        int old=PlayerActivity.moves(id,new int[0],0);
        button(KeyEvent.KEYCODE_DPAD_LEFT,true);
        next();
        assertEquals(old,PlayerActivity.moves(id,new int[0],0));
        button(KeyEvent.KEYCODE_BUTTON_R2,false);
        next();
        assertEquals(0,mode());
        transition(false);
        button(KeyEvent.KEYCODE_DPAD_LEFT,false);
        next();
        tacticalPause();
        button(KeyEvent.KEYCODE_BUTTON_R2,true);
        next();
        assertEquals(old,PlayerActivity.moves(id,new int[0],0));
        // A release outside the slot is not a request.
        touch(1630,779,1640,900);
        next();
        assertEquals(2,mode());
        button(KeyEvent.KEYCODE_BUTTON_Y,true);
        next();
        assertEquals(4,mode());
        layer("empty").recycle();
        button(KeyEvent.KEYCODE_BUTTON_Y,false);
        next();
        button(KeyEvent.KEYCODE_BUTTON_A,true);
        next();
        assertEquals(3,mode());
        layer("selected").recycle();
        button(KeyEvent.KEYCODE_BUTTON_R2,false);
        for(int j=0;j<20;j++) next();
        assertEquals(0,mode());
        button(KeyEvent.KEYCODE_BUTTON_A,false);
        for(int j=0;j<480;j++) next();
        button(KeyEvent.KEYCODE_BUTTON_R2,true);
        next();
        assertEquals(2,mode());
        layer("after").recycle();
        touch(1430,790,1430,790);
        next();
        assertEquals(0,mode());
        button(KeyEvent.KEYCODE_BUTTON_R2,false);
        next();
        nativePanels = true;
        realtime = true;
        view.place(layout);
        button(KeyEvent.KEYCODE_BUTTON_R2,true);
        next();
        assertEquals(2,mode());
        touch(1626,1001,1626,1001);
        next();
        assertEquals(3,mode());
        view.reset();
        assertFalse(view.dismiss());
        compareIdle();
        System.out.println("PASS armed, locked direction, cancel, empty, single activation, touch, exit");
    }

    @Test public void actualEncounter() throws Exception {
        Path area=Path.of(System.getProperty("java.io.tmpdir")).toRealPath();
        Path scratch=Files.createTempDirectory(area,"moves-");
        try {
            Path image=Path.of(System.getProperty("sky.image"));
            assertEquals(CartridgeImport.Result.IMPORTED,CartridgeImport.install(scratch.toFile(),
                    Files.newInputStream(image),new CartridgeImport.Cancellation(),null));
            id=PlayerActivity.open(scratch.toString(),1);
            assertTrue(id>0);
            try {run();} finally {PlayerActivity.close(id);}
        } finally {
            try(var tree=Files.walk(scratch)) {
                for (Path child: tree.sorted(Comparator.reverseOrder()).toList()) Files.delete(child);
            }
        }
    }
}
