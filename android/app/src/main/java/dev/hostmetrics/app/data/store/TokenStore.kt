package dev.hostmetrics.app.data.store

import android.util.Base64
import java.security.GeneralSecurityException
import javax.crypto.Cipher
import javax.crypto.spec.GCMParameterSpec

/** Persists the bearer token exactly once, encrypted, and never in plaintext. */
interface TokenStore {
    fun read(): String?
    fun write(token: String)
    fun clear()
}

/**
 * AES-GCM token storage. The key lives in the Android Keystore; this class only
 * writes Base64 IV+ciphertext to a private preferences file. Any decryption
 * failure clears the entry and forces pairing again instead of keeping a
 * half-usable credential.
 */
class SecureTokenStore(
    private val store: KeyValueStore,
    private val keys: SecretKeyProvider,
) : TokenStore {
    override fun read(): String? = synchronized(this) {
        val iv = store.getString(KEY_IV) ?: return null
        val ciphertext = store.getString(KEY_CIPHERTEXT) ?: return null
        return try {
            val cipher = Cipher.getInstance(TRANSFORMATION)
            cipher.init(
                Cipher.DECRYPT_MODE,
                keys.key(),
                GCMParameterSpec(TAG_BITS, Base64.decode(iv, Base64.NO_WRAP)),
            )
            String(cipher.doFinal(Base64.decode(ciphertext, Base64.NO_WRAP)), Charsets.UTF_8)
        } catch (e: GeneralSecurityException) {
            clearLocked()
            null
        } catch (e: IllegalArgumentException) {
            clearLocked()
            null
        }
    }

    override fun write(token: String) = synchronized(this) {
        val cipher = Cipher.getInstance(TRANSFORMATION)
        cipher.init(Cipher.ENCRYPT_MODE, keys.key())
        val ciphertext = cipher.doFinal(token.toByteArray(Charsets.UTF_8))
        store.putString(KEY_IV, Base64.encodeToString(cipher.iv, Base64.NO_WRAP))
        store.putString(KEY_CIPHERTEXT, Base64.encodeToString(ciphertext, Base64.NO_WRAP))
    }

    override fun clear() = synchronized(this) {
        clearLocked()
    }

    private fun clearLocked() {
        runCatching { store.remove(KEY_IV) }
        runCatching { store.remove(KEY_CIPHERTEXT) }
    }

    companion object {
        private const val TRANSFORMATION = "AES/GCM/NoPadding"
        private const val TAG_BITS = 128
        private const val KEY_IV = "token_iv"
        private const val KEY_CIPHERTEXT = "token_ciphertext"
    }
}
