// java LibraryVisibility.java path/to/material-1.13.0-sources.jar
// Parse descriptions only. No compilation, annotation processing or class loading.
import com.sun.source.tree.*;
import com.sun.source.util.*;
import java.net.URI;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.zip.*;
import javax.tools.*;

final class LibraryVisibility extends TreePathScanner<Void, String> {
    private final DocTrees docs;
    private final Set<String> hidden = new TreeSet<>();

    private LibraryVisibility(JavacTask task) { docs = DocTrees.instance(task); }

    private boolean hidden() {
        String comment = docs.getDocComment(getCurrentPath());
        return comment != null && comment.contains("@hide");
    }

    @Override public Void visitClass(ClassTree tree, String enclosing) {
        if (tree.getSimpleName().length() == 0) return null;
        String prefix = enclosing == null
                ? getCurrentPath().getCompilationUnit().getPackageName().toString().replace('.', '/') + "/"
                : enclosing + "$";
        String owner = prefix + tree.getSimpleName();
        if (hidden()) hidden.add(owner);
        return super.visitClass(tree, owner);
    }

    @Override public Void visitVariable(VariableTree field, String owner) {
        if (hidden()) hidden.add(owner + "\t" + field.getName());
        return null;
    }

    @Override public Void visitMethod(MethodTree method, String owner) {
        if (hidden()) hidden.add(owner + "\t" + method.getName() + "/" + method.getParameters().size());
        return null;
    }

    public static void main(String[] args) throws Exception {
        var inputs = new ArrayList<JavaFileObject>();
        try (ZipFile archive = new ZipFile(Path.of(args[0]).toFile())) {
            var entries = archive.entries();
            while (entries.hasMoreElements()) {
                var entry = entries.nextElement();
                if (!entry.getName().endsWith(".java")) continue;
                String source;
                try (var in = archive.getInputStream(entry)) {
                    source = new String(in.readAllBytes(), StandardCharsets.UTF_8);
                }
                inputs.add(new SimpleJavaFileObject(URI.create("string:///" + entry.getName()), JavaFileObject.Kind.SOURCE) {
                    @Override public CharSequence getCharContent(boolean ignore) { return source; }
                });
            }
        }
        var compiler = ToolProvider.getSystemJavaCompiler();
        var diagnostics = new DiagnosticCollector<JavaFileObject>();
        var task = (JavacTask)compiler.getTask(null, null, diagnostics, List.of("-proc:none"), null, inputs);
        var visitor = new LibraryVisibility(task);
        for (var file : task.parse()) visitor.scan(file, null);
        for (var error : diagnostics.getDiagnostics()) {
            if (error.getKind() == Diagnostic.Kind.ERROR) throw new IllegalArgumentException(error.toString());
        }
        System.out.println("# Java source declarations marked @hide in " + Path.of(args[0]).getFileName());
        visitor.hidden.forEach(System.out::println);
    }
}
