package dev.rnkit.jni;

import java.lang.reflect.InvocationHandler;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.lang.reflect.Proxy;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.LinkedHashSet;
import java.util.concurrent.atomic.AtomicLong;

/**
 * Forwards the calls on a Java interface to the Rust value behind `handle`.
 * The crate carries this class compiled. Build it again with `java/build.sh`.
 */
final class Callback implements InvocationHandler {
    private final long handle;

    private Callback(long handle) {
        this.handle = handle;
    }

    static Object create(Class<?> type, long handle) {
        return Proxy.newProxyInstance(type.getClassLoader(), new Class<?>[] {type}, new Callback(handle));
    }

    @Override
    public Object invoke(Object proxy, Method method, Object[] args) throws Throwable {
        if (method.getDeclaringClass() == Object.class) {
            String name = method.getName();
            if (name.equals("equals")) {
                return proxy == args[0];
            }
            if (name.equals("hashCode")) {
                return System.identityHashCode(proxy);
            }
            return proxy.getClass().getInterfaces()[0].getName() + "@rust" + Integer.toHexString(System.identityHashCode(proxy));
        }
        return call(handle, proxy, method, args);
    }

    /** Default result of an event delivered to a view that has gone away. */
    static Object detached(Method method) {
        Class<?> result = method.getReturnType();
        if (!result.isPrimitive() || result == void.class) return null;
        return java.lang.reflect.Array.get(java.lang.reflect.Array.newInstance(result, 1), 0);
    }

    /** The name and the parameter types of a method, such as `onClick(Landroid/view/View;)`. */
    static String describe(Method method) {
        StringBuilder out = new StringBuilder(method.getName()).append('(');
        for (Class<?> type : method.getParameterTypes()) {
            append(out, type);
        }
        return out.append(')').toString();
    }

    private static void append(StringBuilder out, Class<?> type) {
        if (type.isArray()) {
            out.append('[');
            append(out, type.getComponentType());
        } else if (type == boolean.class) {
            out.append('Z');
        } else if (type == byte.class) {
            out.append('B');
        } else if (type == char.class) {
            out.append('C');
        } else if (type == short.class) {
            out.append('S');
        } else if (type == int.class) {
            out.append('I');
        } else if (type == long.class) {
            out.append('J');
        } else if (type == float.class) {
            out.append('F');
        } else if (type == double.class) {
            out.append('D');
        } else if (type == void.class) {
            out.append('V');
        } else {
            out.append('L').append(type.getName().replace('.', '/')).append(';');
        }
    }

    @Override
    @SuppressWarnings("deprecation")
    protected void finalize() {
        release(handle);
    }

    private static native Object call(long handle, Object proxy, Method method, Object[] args) throws Throwable;

    private static native void release(long handle);

    /** A holder for the Rust value at `handle`, which an object of a class that Rust wrote keeps. */
    static AtomicLong peer(long handle) {
        return new Peer(handle);
    }

    static native void drop(long handle);

    /**
     * For a class that Rust is about to write below `above` with `interfaces`: the result types
     * that the types above declare for each of `methods`. A method is written as `describe`
     * writes one. Its element has one descriptor in every line.
     */
    static String[] results(Class<?> above, Class<?>[] interfaces, String[] methods) {
        HashMap<String, LinkedHashSet<String>> found = new HashMap<>();
        HashSet<String> names = new HashSet<>();
        for (String method : methods) {
            found.put(method, new LinkedHashSet<String>());
            names.add(method.substring(0, method.indexOf('(')));
        }
        HashSet<Class<?>> seen = new HashSet<>();
        collect(above, seen, names, found);
        for (Class<?> type : interfaces) {
            collect(type, seen, names, found);
        }
        String[] out = new String[methods.length];
        for (int at = 0; at < methods.length; at++) {
            StringBuilder lines = new StringBuilder();
            for (String result : found.get(methods[at])) {
                lines.append(result).append('\n');
            }
            out[at] = lines.toString();
        }
        return out;
    }

    private static void collect(
            Class<?> type, HashSet<Class<?>> seen, HashSet<String> names, HashMap<String, LinkedHashSet<String>> found) {
        if (type == null || !seen.add(type)) {
            return;
        }
        for (Method method : type.getDeclaredMethods()) {
            int flags = method.getModifiers();
            if (Modifier.isStatic(flags) || Modifier.isPrivate(flags) || !names.contains(method.getName())) {
                continue;
            }
            LinkedHashSet<String> results = found.get(describe(method));
            if (results != null) {
                StringBuilder result = new StringBuilder();
                append(result, method.getReturnType());
                results.add(result.toString());
            }
        }
        collect(type.getSuperclass(), seen, names, found);
        for (Class<?> next : type.getInterfaces()) {
            collect(next, seen, names, found);
        }
    }

    /**
     * The first of `methods` that an object of a class below `above` with `interfaces` has no
     * body for, as Java prints the method, or null. A method is its name and its descriptor,
     * such as `run()V`.
     *
     * Rust asks about the methods of the public API that the types above leave without a body
     * and that it gives no body itself. The answer comes from the lists of what each type
     * declares. No member is looked up by its name, so nothing is asked of the platform that it
     * hides from applications.
     */
    static String missing(Class<?> above, Class<?>[] interfaces, String[] methods) {
        HashMap<Class<?>, Method[]> declared = new HashMap<>();
        for (String method : methods) {
            Method open = open(above, interfaces, method, declared);
            if (open != null) {
                return open.toString();
            }
        }
        return null;
    }

    /** The declaration without a body that a call of `method` ends at. Null when the call finds a body. */
    private static Method open(
            Class<?> above, Class<?>[] interfaces, String method, HashMap<Class<?>, Method[]> declared) {
        // The nearest class that declares the method decides.
        for (Class<?> at = above; at != null; at = at.getSuperclass()) {
            Method own = own(at, method, declared);
            if (own != null) {
                return Modifier.isAbstract(own.getModifiers()) ? own : null;
            }
        }
        // No class declares it. A default body of an interface answers, unless an interface
        // below that one declares the method without a body again.
        ArrayList<Method> all = new ArrayList<>();
        HashSet<Class<?>> seen = new HashSet<>();
        for (Class<?> next : interfaces) {
            gather(next, method, seen, all, declared);
        }
        for (Class<?> at = above; at != null; at = at.getSuperclass()) {
            for (Class<?> next : at.getInterfaces()) {
                gather(next, method, seen, all, declared);
            }
        }
        Method open = null;
        for (Method body : all) {
            if (Modifier.isAbstract(body.getModifiers())) {
                if (open == null) {
                    open = body;
                }
                continue;
            }
            boolean taken = false;
            for (Method other : all) {
                taken |= other != body
                        && Modifier.isAbstract(other.getModifiers())
                        && body.getDeclaringClass().isAssignableFrom(other.getDeclaringClass());
            }
            if (!taken) {
                return null;
            }
        }
        // Null too when this device has no such method: nothing calls it.
        return open;
    }

    private static void gather(
            Class<?> type, String method, HashSet<Class<?>> seen, ArrayList<Method> all,
            HashMap<Class<?>, Method[]> declared) {
        if (!seen.add(type)) {
            return;
        }
        Method own = own(type, method, declared);
        if (own != null) {
            all.add(own);
        }
        for (Class<?> next : type.getInterfaces()) {
            gather(next, method, seen, all, declared);
        }
    }

    /** The method that `type` itself declares with the name and the descriptor of `method`. */
    private static Method own(Class<?> type, String method, HashMap<Class<?>, Method[]> declared) {
        Method[] all = declared.get(type);
        if (all == null) {
            // The whole list, which leaves out what the platform hides. `getDeclaredMethod`
            // with a name would ask for a hidden method of that name, and Android logs that.
            all = type.getDeclaredMethods();
            declared.put(type, all);
        }
        int end = method.indexOf('(');
        for (Method one : all) {
            String name = one.getName();
            int flags = one.getModifiers();
            if (name.length() != end
                    || !method.startsWith(name)
                    || Modifier.isStatic(flags)
                    || Modifier.isPrivate(flags)) {
                continue;
            }
            StringBuilder text = new StringBuilder(describe(one));
            append(text, one.getReturnType());
            if (method.contentEquals(text)) {
                return one;
            }
        }
        return null;
    }
}
