package org.skyfoundation.player;

import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.Comparator;
import java.util.concurrent.*;
import java.util.stream.Stream;

/** Windows JNI, one session per producer thread. No GL, window, slot import or speaker. */
public final class DisplaysHostCheck {
    private static final long RATE = 33513982L, PERIOD = 560190L * 1000000000L;
    private static final int LAST = 28276;
    private static final int[] SHOTS = {1180,1268,1302,4418,4948,5234,22371,27251,27401,27912};
    private static final int SINGLE = 0, LOWER = 1, CHANGING = 2;

    static void require(boolean valid, String why) {
        if (!valid) throw new AssertionError(why);
    }

    static final class Replay {
        final int[] keys, x, y;
        final Path shots;
        Replay(Path file, Path shots, int frames) throws Exception {
            this.shots = shots;
            keys = new int[frames+1];
            x = new int[frames+1]; y = new int[frames+1];
            Arrays.fill(x,-1); Arrays.fill(y,-1);
            require(Files.size(file) < 65536,"input limit");
            for (String line : Files.readString(file).trim().split("\\s+")) {
                String[] fields = line.split(",");
                require(fields.length == 3 || fields.length == 5,"input fields");
                int a = Integer.parseInt(fields[0]), b = Integer.parseInt(fields[1]);
                require(a>0 && a<=b && b<=150000,"input range");
                for (int i=a; i<=Math.min(b,frames); i++) {
                    keys[i] |= Integer.parseInt(fields[2]);
                    if (fields.length == 5) {
                        x[i] = Integer.parseInt(fields[3]);
                        y[i] = Integer.parseInt(fields[4]);
                    }
                }
            }
        }
        void compare(int frame, int[] pixels) throws Exception {
            if (Arrays.binarySearch(SHOTS,frame)<0) return;
            compareAt(frame,pixels);
        }
        void compareAt(int frame, int[] pixels) throws Exception {
            Path path = shots.resolve(frame+".bmp");
            require(Files.size(path)==54L+4L*pixels.length,"BMP size");
            ByteBuffer data = ByteBuffer.wrap(Files.readAllBytes(path)).order(ByteOrder.LITTLE_ENDIAN);
            require(data.getInt(10)==54 && data.getInt(18)==256 && data.getInt(22)==-384
                    && data.getInt(26)==0x200001 && data.getInt(30)==0,"BMP layout");
            for (int i=0;i<pixels.length;i++) if (data.getInt(54+i*4)!=pixels[i])
                throw new AssertionError("image mismatch at frame "+frame+" pixel "+i);
        }
    }

    private static final class Target implements PlayerTarget {
        int uploads, draws, w, h;
        public void resize(int width,int height) { w=width; h=height; }
        public void upload(int[] pixels,int width,int height) {
            require(width>0 && height>0 && width*height<=pixels.length,"bad upload");
            uploads++;
        }
        public void draw(int[] q,int count,int phase,boolean mix) {
            require(w>0 && h>0 && uploads>0 && count>0 && count*PlayerFrame.WORDS<=q.length
                    && phase>=0 && phase<=PlayerFrame.ONE,"bad draw");
            draws++;
        }
    }

    private static final class Run {
        final Replay input;
        final int mode;
        final PlayerFeed feed = new PlayerFeed();
        final Target target = new Target();
        final PlayerBlitter draw = new PlayerBlitter(target);
        final MessageDigest digest = MessageDigest.getInstance("SHA-256");
        final ByteBuffer buffer = ByteBuffer.allocate(2*PlayerFrame.PANEL*4).order(ByteOrder.LITTLE_ENDIAN);
        final short[] sound = new short[2048];
        final long[] work;
        final byte[][] observations;
        PlayerLayout view;
        int frames, hz, low, phases, movement, generations;
        int missed, secondary60, secondary120;
        long epoch = 1, paused;
        boolean dual;

        Run(Replay input,int mode) throws Exception {
            this.input=input; this.mode=mode;
            work=new long[input.keys.length-1];
            observations=new byte[work.length][];
            feed.reset(epoch);
            surface(1);
        }

        // Logical main is whichever panel owns the activity. A lower-panel
        // launch has no eligible 1240x1080 alternative and remains stacked.
        void surface(int frame) {
            boolean next = mode==CHANGING && !(frame>=1240 && frame<1330)
                    && !(frame>=4418 && frame<4948) && !(frame>=27950 && frame<28100);
            int nextHz = mode==SINGLE || (mode==CHANGING && (frame<1180 || (frame>=4948 && frame<27251))) ? 60 : 120;
            int width = mode==LOWER ? 1240 : 1920;
            if (view==null || hz!=nextHz || dual!=next) {
                dual=next;
                hz=nextHz;
                view=new PlayerLayout(width,1080,!dual);
                generations++;
            }
        }

        void publish(long id,long now) throws Exception {
            int step=++frames;
            PlayerFrame f=feed.writer();
            int flags=PlayerFrame.EXTEND|PlayerFrame.READ_WINDOWS|(dual?PlayerFrame.LOWER_MAP:0);
            long start=System.nanoTime();
            int n=PlayerActivity.frame(id,input.keys[step],input.x[step],input.y[step],
                    view.surfaceWidth,view.surfaceHeight,flags,f.panels,sound,
                    f.atlas,f.commands,f.map,f.data);
            if (n<0 || n>sound.length/2) throw new AssertionError("JNI step "+step);
            f.finish(epoch,step,0,view.surfaceWidth,view.surfaceHeight);
            require(feed.publish(f),"publication");
            work[step-1]=System.nanoTime()-start;
            if (work[step-1] > 1000000000L/hz) missed++;
            long deadline=step*(PERIOD/RATE)+(step*(PERIOD%RATE)+RATE-1)/RATE;
            require(f.due==deadline+paused && f.due<=now && f.data[3]==0,"debt at "+step);
            if (f.moving()) movement++;
            input.compare(step,f.panels);
            buffer.asIntBuffer().put(f.panels);
            digest.update(buffer.array(),0,f.panels.length*4);
            buffer.asShortBuffer().put(sound,0,n*2);
            digest.update(buffer.array(),0,n*4);
            buffer.putLong(0,f.due-paused);
            buffer.putInt(8,n);
            digest.update(buffer.array(),0,12);
            observations[step-1]=digest.digest();
        }

        void play(long id) throws Exception {
            require(PlayerActivity.poll(id,0)==16715114*4,"first deadline");
            long ticks=0,now=0;
            while (frames<work.length) {
                surface(frames+1);
                long previousTick=ticks;
                ticks+=120/hz;
                long active=(ticks*1000000000L+119)/120;
                now=paused+active;
                int plan=PlayerActivity.poll(id,now);
                require(plan>=0 && (plan&3)<=1,"reservation");
                if ((plan&3)==1) publish(id,now);
                long cycles=(active/1000000000L)*RATE+(active%1000000000L)*RATE/1000000000L;
                require(frames==cycles/560190L,"cadence");
                long sample=now-PlayerFeed.LAG_NS;
                PlayerFrame shown=feed.acquire(sample,hz==120);
                if (shown!=null) {
                    try {
                        require(shown.epoch==epoch && shown.serial<=frames,"old selection");
                        int post=draw.draw(shown,view,true,hz==120,sample);
                        if(post==2) phases++;
                    } finally { feed.release(shown); }
                }
                // A rate change can fall between two bottom-panel deadlines.
                // Never lock the 60 Hz consumer to the parity of the main tick.
                if(dual && ticks/2>previousTick/2){
                    PlayerFrame bottom=feed.acquire(now,false);
                    if (bottom!=null) {
                        require(bottom.epoch==epoch && bottom.serial==frames,"lower borrow");
                        low++;
                        if(hz==60) secondary60++; else secondary120++;
                        feed.release(bottom);
                    }
                }
                if (mode==CHANGING && paused==0 && frames==4418) {
                    require(PlayerActivity.flush(id,now)==0,"suspend");
                    PlayerFrame old=feed.acquire(now,false);
                    feed.reset(++epoch);
                    require(old!=null && !feed.publish(old) && feed.acquire(now,false)==null,"expired frame");
                    feed.release(old);
                    paused=9_000_000_000L;
                    now+=paused;
                    int resume=PlayerActivity.poll(id,now);
                    require(resume>0 && (resume&3)==0 && resume==PlayerActivity.poll(id,now),"wake catch-up");
                }
            }
            require(PlayerActivity.flush(id,now)==0,"flush");
            Arrays.sort(work);
            System.out.printf("mode=%d steps=%d generations=%d main=%d secondary_borrows=%d phases=%d moving=%d over_budget=%d p50_us=%d p95_us=%d p99_us=%d max_us=%d%n",
                mode,frames,generations,target.draws,low,phases,movement,missed,work[(frames-1)/2]/1000,
                work[(frames*95-1)/100]/1000,work[(frames*99-1)/100]/1000,work[frames-1]/1000);
        }
    }

    private static byte[][] session(Path root,Replay inputs,int mode) throws Exception {
        Run run=new Run(inputs,mode);
        long handle=PlayerActivity.open(root.toString(),1);
        require(handle>0,"new session");
        try { run.play(handle); }
        finally { PlayerActivity.close(handle); }
        require(PlayerActivity.poll(handle,0)<0,"stale JNI handle");
        if(mode==CHANGING) require(run.secondary60>0 && run.secondary120>0 && run.generations>3 && run.paused!=0,"transitions");
        return run.observations;
    }

    public static void main(String[] args) throws Exception {
        int frames=Integer.getInteger("sky.frames",LAST);
        require(frames>=5234 && frames<=LAST,"invalid limit");
        Replay input=new Replay(Path.of(args[1]),Path.of(args[2]),frames);
        Path scope=Path.of(System.getProperty("java.io.tmpdir")).toRealPath();
        Path scratch=Files.createTempDirectory(scope,"dual-");
        System.loadLibrary("sky_player");
        try {
            CartridgeImport.Result installed=CartridgeImport.install(scratch.toFile(),Files.newInputStream(Path.of(args[0])),
                    new CartridgeImport.Cancellation(),null);
            require(installed==CartridgeImport.Result.IMPORTED,"preflight");
            ExecutorService tasks=Executors.newFixedThreadPool(3);
            try {
                java.util.List<Future<byte[][]>> results=new java.util.ArrayList<>();
                for(int i=0;i<3;i++){
                    int mode=i;
                    Path qa=Files.createDirectory(scratch.resolve("qa"+mode));
                    // Link only our temporary validated pair. Never link the user input.
                    for(String name:new String[]{"game.nds","game.sha256"})
                        Files.createLink(qa.resolve(name),scratch.resolve("cartridge").resolve(name));
                    results.add(tasks.submit(()->session(qa,input,mode)));
                }
                byte[][] expected=results.get(0).get();
                for(int i=1;i<results.size();i++){
                    byte[][] actual=results.get(i).get();
                    for(int j=0;j<frames;j++) if(!Arrays.equals(expected[j],actual[j]))
                        throw new AssertionError("panel/audio/timing divergence mode="+i+" step="+(j+1));
                }
                System.out.println("PASS routes=3 matched_steps="+frames);
            } finally { tasks.shutdown(); tasks.awaitTermination(15,TimeUnit.MINUTES); }
        } finally {
            try(Stream<Path> files=Files.walk(scratch)) {
                for(Path p:files.sorted(Comparator.reverseOrder()).toList()) Files.delete(p);
            }
        }
    }
}
