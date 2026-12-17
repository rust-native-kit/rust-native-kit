package dev.rnkit

import android.content.Context
import android.os.Build
import android.util.Log
import java.lang.reflect.Modifier

/** Debug-only. Resolve a shipped AAR without executing its methods or class initializers. */
internal object LibraryAbi {
    private fun Class<*>.descriptor(): String = when {
        isArray -> name.replace('.', '/')
        !isPrimitive -> "L" + name.replace('.', '/') + ";"
        else -> when (this) {
            java.lang.Boolean.TYPE -> "Z"
            java.lang.Byte.TYPE -> "B"
            java.lang.Character.TYPE -> "C"
            java.lang.Short.TYPE -> "S"
            java.lang.Integer.TYPE -> "I"
            java.lang.Long.TYPE -> "J"
            java.lang.Float.TYPE -> "F"
            java.lang.Double.TYPE -> "D"
            java.lang.Void.TYPE -> "V"
            else -> error(name)
        }
    }

    private fun args(types: Array<Class<*>>) = types.joinToString("", "(", ")") { it.descriptor() }

    private fun signatures(type: Class<*>): Map<String, Boolean> = buildMap {
        for (field in type.declaredFields) put(field.name + field.type.descriptor(), Modifier.isStatic(field.modifiers))
        for (method in type.declaredMethods) {
            val key = method.name + args(method.parameterTypes) + method.returnType.descriptor()
            put(key, Modifier.isStatic(method.modifiers))
        }
        for (ctor in type.declaredConstructors) put("<init>" + args(ctor.parameterTypes) + "V", false)
    }

    fun verify(context: Context) {
        fun load(name: String) = Class.forName(name.replace('/', '.'), false, context.classLoader)
        var types = 0
        var references = 0
        var edges = 0
        var resolved = 0
        var newer = 0
        var owner = ""
        var skip = false
        var members = emptyMap<String, Boolean>()
        val mismatches = mutableListOf<String>()
        context.assets.open("abi.tsv").bufferedReader().useLines { rows ->
            rows.drop(1).forEach { row ->
                val (kind, level, key, ancestors) = row.split('\t')
                val future = level.toInt() > Build.VERSION.SDK_INT
                if (kind == "type" || kind == "ref") {
                    owner = key
                    skip = future
                    if (skip) {
                        newer++
                        return@forEach
                    }
                    val klass = load(key)
                    for (parent in ancestors.split(',').filter { it.isNotEmpty() }) {
                        if (!load(parent).isAssignableFrom(klass)) mismatches.add("$key !is $parent")
                        edges++
                    }
                    members = if (kind == "type") {
                        types++
                        signatures(klass)
                    } else {
                        references++
                        emptyMap()
                    }
                } else if (skip || future) {
                    newer++
                } else {
                    check(kind == "static" || kind == "instance")
                    if (members[key] != (kind == "static")) mismatches.add("$owner $kind $key")
                    else resolved++
                }
            }
        }
        Log.i("RnkitBinding", "ABI types=$types references=$references edges=$edges members=$resolved newer=$newer missing=${mismatches.size}")
        mismatches.take(15).forEach { Log.e("RnkitBinding", "ABI mismatch $it") }
        check(mismatches.isEmpty() && types > 0 && references > 0 && resolved > 0)
    }
}
