package org.skyfoundation.player;

import java.io.DataInputStream;
import java.io.DataOutputStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.HexFormat;
import static org.skyfoundation.player.DisplaysHostCheck.require;

/** One Windows JVM, one player, one session. Host outputs are compared in memory. */
public final class EngineResumeCheck {
    private static final long RATE=33513982L, PERIOD=560190L*1000000000L;
    private static final int[] FIRST={
        1180,1494,4170,5234,6274,6869,8393,9483,10469,13125,17853,20781,24120,
        26500,27401,27912,29078,29382,31450,31566,32331,34352,35006,35905,36497,
        38369,39369,40791,42682,49225,50871,54303,57113,61791,63791,68638,68680,
        68710,68715,68740,68785,68820,68889,68955,69010,69032,69078,69124,69250,
        69490,69846,70050};
    private static final int[] RESUME={621,809,930,1088,1270,1588,1865,2100,2500,3050};
    private static final int WIDTH=1920, HEIGHT=1080;
    private final PlayerFeed feed=new PlayerFeed();
    private final short[] sound=new short[2048];
    private final ByteBuffer buffer=ByteBuffer.allocate(2*PlayerFrame.PANEL*4).order(ByteOrder.LITTLE_ENDIAN);
    private final MessageDigest audio=MessageDigest.getInstance("SHA-256");
    private final MessageDigest video=MessageDigest.getInstance("SHA-256");
    private final MessageDigest record=MessageDigest.getInstance("SHA-256");
    private final int pass;
    private final int[] shots;
    private final int length;
    private final DisplaysHostCheck.Replay inputs;
    private final EngineResumeGeneration store;
    private final Path reference;
    private long epoch=1, pause, pairs;
    private int seen;

    private EngineResumeCheck(int pass, Path input, Path reference, EngineResumeGeneration store) throws Exception {
        this.pass=pass;
        this.reference=reference;
        this.store=store;
        shots=pass==0?FIRST:RESUME;
        length=shots[shots.length-1];
        inputs=new DisplaysHostCheck.Replay(input,reference.resolve("target/evidence/frames"),length);
        feed.reset(epoch);
    }

    private static long deadline(int step) {
        return step*(PERIOD/RATE)+(step*(PERIOD%RATE)+RATE-1)/RATE;
    }

    private void park(long id,long now,boolean committed) throws Exception {
        require(PlayerActivity.flush(id,now)==0,"pause flush");
        store.check(committed);
        PlayerFrame held=feed.acquire(now,false);
        feed.reset(++epoch);
        require(held!=null && !feed.publish(held) && feed.acquire(now,false)==null,"stale publication");
        feed.release(held);
        long gap=pass==2?31_000_000_000L:9_000_000_000L;
        pause+=gap;
        int plan=PlayerActivity.poll(id,now+gap);
        require(plan>0 && (plan&3)==0 && plan==PlayerActivity.poll(id,now+gap),"wake credit");
        store.check(committed);
    }

    private void compareOutput(PlayerFrame f, int step, int n, DataOutputStream write,DataInputStream read)
            throws Exception {
        if (Arrays.binarySearch(shots,step)>=0) {
            inputs.compareAt(step,f.panels);
            seen++;
        }
        buffer.asShortBuffer().put(sound,0,n*2);
        audio.update(buffer.array(),0,n*4);
        pairs+=n;
        if(pass!=0) record.update(buffer.array(),0,n*4);
        if(step%60==0 || pass!=0) {
            buffer.asIntBuffer().put(f.panels);
            if(step%60==0) video.update(buffer.array());
            if(pass!=0) record.update(buffer.array());
        }
        if(pass==0)return;
        // Hold only a digest per frame across the two fresh JVMs.
        buffer.putLong(0,f.due-pause);
        buffer.putInt(8,n);
        record.update(buffer.array(),0,12);
        byte[] current=record.digest();
        if(write!=null)write.write(current);
        if(read!=null && !Arrays.equals(read.readNBytes(32),current))
            throw new AssertionError("resume diverged at step "+step);
    }

    private void drive(long id, Path witness) throws Exception {
        require(PlayerActivity.poll(id,0)==16715114*4,"initial deadline");
        long start=System.nanoTime();
        long[] durations=new long[length];
        try(DataOutputStream write=pass==1?new DataOutputStream(Files.newOutputStream(witness,StandardOpenOption.CREATE_NEW)):null;
            DataInputStream read=pass==2?new DataInputStream(Files.newInputStream(witness)):null) {
            for(int step=1;step<=length;++step){
                long now=deadline(step)+pause;
                int plan=PlayerActivity.poll(id,now);
                if(plan<0 || (plan&3)!=1) throw new AssertionError("credit at step "+step);
                PlayerFrame f=feed.writer();
                long before=System.nanoTime();
                int n=PlayerActivity.frame(id,inputs.keys[step],inputs.x[step],inputs.y[step],
                        WIDTH,HEIGHT,PlayerFrame.EXTEND|PlayerFrame.READ_WINDOWS|PlayerFrame.LOWER_MAP,
                        f.panels,sound,f.atlas,f.commands,f.map,f.data);
                if(n<0 || n>sound.length/2)throw new AssertionError("JNI error "+n+" at step "+step);
                f.finish(epoch,step,0,WIDTH,HEIGHT);
                require(f.due==now && f.data[3]==0 && feed.publish(f),"publication or lost tick");
                durations[step-1]=System.nanoTime()-before;
                compareOutput(f,step,n,write,read);
                if (pass==0 && step==68680)park(id,now,false);
                if (pass==0 && step==68955 || pass!=0 && step==1588)park(id,now,true);
                if (pass==0 && (step==68740 || step==68820))store.check(false);
                if (step%10000==0 || step==27251 || step==68955) {
                    System.out.printf("phase=%d step=%d elapsed_ms=%d%n",pass,step,(System.nanoTime()-start)/1000000);
                }
            }
            if(read!=null)require(read.read()==-1,"extra reference frames");
        }
        require(seen==shots.length,"capture count");
        require(PlayerActivity.flush(id,deadline(length)+pause)==0,"final flush");
        store.check(true);
        Path log=reference.resolve(pass==0?"result.log":"resume.log");
        require(Files.size(log)<1024*1024,"reference too large");
        String report=Files.readAllLines(log).stream().filter(s->s.startsWith("checks=")).findFirst().orElseThrow();
        String supported="checks="+(length/60)+" pixels="+HexFormat.of().formatHex(video.digest())
                +" audio="+HexFormat.of().formatHex(audio.digest())+" states=";
        require(report.startsWith(supported),"native panels or PCM changed");
        require(report.endsWith(" save="+store.digest()),"reference save mismatch");
        Arrays.sort(durations);
        System.out.printf("phase=%d steps=%d shots=%d sampled_pairs=%d stereo=%d pauses=%d elapsed_ms=%d p50_us=%d p95_us=%d p99_us=%d%n",
                pass,length,seen,length/60,pairs,epoch-1,(System.nanoTime()-start)/1000000,
                durations[(length-1)/2]/1000,durations[(length*95-1)/100]/1000,durations[(length*99-1)/100]/1000);
    }

    public static void main(String[] args) throws Exception {
        require(args.length==5,"expected pass, isolated root, image, input, and reference");
        int pass=Integer.parseInt(args[0]);
        require(pass>=0&&pass<=2,"phase");
        Path lab=Path.of(System.getProperty("java.io.tmpdir")).toRealPath();
        Path scratch=Path.of(args[1]).toRealPath();
        require(scratch.getParent().equals(lab) && scratch.getFileName().toString().startsWith("run-"),"scope");
        Path root=scratch.resolve("app");
        System.loadLibrary("sky_player");
        if(pass==0) {
            Files.createDirectory(root);
            CartridgeImport.Result result=CartridgeImport.install(root.toFile(),Files.newInputStream(Path.of(args[2])),
                    new CartridgeImport.Cancellation(),null);
            require(result==CartridgeImport.Result.IMPORTED,"image admission");
        }
        require(root.toRealPath().equals(root) && CartridgeImport.valid(root.toFile()),"cartridge");
        String image=Files.readString(root.resolve("cartridge/game.sha256")).trim();
        Path reference=Path.of(args[4]);
        EngineResumeGeneration store=new EngineResumeGeneration(root,reference,image);
        store.check(pass!=0);
        EngineResumeCheck session=new EngineResumeCheck(pass,Path.of(args[3]),reference,store);
        long start=System.nanoTime();
        long handle=PlayerActivity.open(root.toString(),1);
        require(handle>0,"player startup");
        try {
            System.out.printf("phase=%d open_ms=%d%n",pass,(System.nanoTime()-start)/1000000);
            session.drive(handle,scratch.resolve("resume.checks"));
        } finally {PlayerActivity.close(handle);}
        require(PlayerActivity.poll(handle,0)<0,"old handle");
        store.check(true);
        System.out.println("PASS closed=true generations=1");
    }
}
