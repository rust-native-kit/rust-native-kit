# Rust opens these classes by their JVM names and calls into them via JNI.
-keep class dev.rnkit.Components { *; }
-keep class dev.rnkit.RnkitList {
    public <init>(android.content.Context,long,int,int,boolean);
    public void change(int,int,long,int,boolean);
    public void metadata(java.lang.String,java.lang.String);
    private native <methods>;
}
-keep class dev.rnkit.RnkitImages {
    public static void start(android.content.Context,long,java.lang.String,int,int,boolean);
    public static void cancel(long);
    private native <methods>;
}
-keep class dev.rnkit.RnkitResults {
    public <init>();
}
