package dev.rnkit

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.AtomicFile
import android.util.Base64
import java.io.File
import java.io.FileNotFoundException
import java.security.KeyStore
import java.security.MessageDigest
import java.util.function.BiFunction
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/** Only the application context outlives an Activity. Disk I/O and Keystore
 * calls happen on the Rust worker, never during Activity construction. */
class RnkitSecrets : BiFunction<Context, Array<String>, String?> {
    private companion object {
        const val ALIAS = "dev.rnkit.secrets.v1"
        const val AES_GCM = "AES/GCM/NoPadding"
        const val IV_SIZE = 12
        val lock = Any()
    }

    private fun key(alias: String, create: Boolean): SecretKey {
        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        val existing = store.getKey(alias, null)
        if (existing != null) return existing as SecretKey
        check(create && !store.containsAlias(alias))
        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        generator.init(
            KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .build()
        )
        return generator.generateKey()
    }

    // Read-only migration for apps that previously stored a wrapped value in
    // SharedPreferences. A missing key or a corrupt record must stop migration.
    private fun legacy(context: Context, args: Array<String>): String? {
        val prefs = context.getSharedPreferences(args[1], Context.MODE_PRIVATE)
        val value = prefs.getString(args[2], null)
        val iv = prefs.getString(args[3], null)
        if (value == null && iv == null) return null
        val cipher = Cipher.getInstance(AES_GCM)
        cipher.init(Cipher.DECRYPT_MODE, key(args[4], false),
            GCMParameterSpec(128, Base64.decode(checkNotNull(iv), Base64.NO_WRAP)))
        return String(cipher.doFinal(Base64.decode(checkNotNull(value), Base64.NO_WRAP)), Charsets.UTF_8)
    }

    override fun apply(context: Context, args: Array<String>): String? = synchronized(lock) {
        if (args[0] == "legacy") return@synchronized legacy(context, args)
        // Length-prefix the namespace so every (service, item) has its own
        // authenticated identity, including names with delimiters or Unicode.
        val label = "${args[1].length}:${args[1]}${args[2]}".toByteArray(Charsets.UTF_8)
        val digest = MessageDigest.getInstance("SHA-256").digest(label)
        val filename = Base64.encodeToString(digest, Base64.URL_SAFE or Base64.NO_WRAP or Base64.NO_PADDING)
        val dir = File(context.noBackupFilesDir, "rnkit-secrets")
        check(dir.isDirectory || dir.mkdirs())
        val file = AtomicFile(File(dir, filename))
        when (args[0]) {
            "get" -> {
                val bytes = try {
                    file.openRead().use { it.readBytes() }
                } catch (e: FileNotFoundException) {
                    if (file.baseFile.exists() || File(dir, "$filename.bak").exists()) throw e
                    return@synchronized null
                }
                check(bytes.size >= IV_SIZE + 16)
                val cipher = Cipher.getInstance(AES_GCM)
                cipher.init(Cipher.DECRYPT_MODE, key(ALIAS, false), GCMParameterSpec(128, bytes, 0, IV_SIZE))
                cipher.updateAAD(label)
                String(cipher.doFinal(bytes, IV_SIZE, bytes.size - IV_SIZE), Charsets.UTF_8)
            }
            "set" -> {
                val cipher = Cipher.getInstance(AES_GCM)
                cipher.init(Cipher.ENCRYPT_MODE, key(ALIAS, true))
                cipher.updateAAD(label)
                val bytes = cipher.iv + cipher.doFinal(args[3].toByteArray(Charsets.UTF_8))
                check(cipher.iv.size == IV_SIZE)
                val stream = file.startWrite()
                try {
                    stream.write(bytes)
                    file.finishWrite(stream)
                } catch (e: Throwable) {
                    file.failWrite(stream)
                    throw e
                }
                check(file.openRead().use { it.readBytes() }.contentEquals(bytes))
                ""
            }
            "remove" -> {
                file.delete()
                check(!file.baseFile.exists() && !File(dir, "$filename.bak").exists())
                ""
            }
            else -> error("Unknown secret operation")
        }
    }
}
