package dev.hostmetrics.app.net

import dev.hostmetrics.app.BuildConfig
import java.security.SecureRandom
import java.util.concurrent.TimeUnit
import javax.net.ssl.SSLContext
import javax.net.ssl.SSLSocketFactory
import javax.net.ssl.TrustManager
import javax.net.ssl.X509TrustManager
import okhttp3.ConnectionSpec
import okhttp3.OkHttpClient

/** Builds OkHttp clients with strict TLS and no cleartext fallback. */
object HttpClients {
    fun pinned(fingerprint: ByteArray, sse: Boolean = false): OkHttpClient {
        val trustManager = FingerprintTrustManager(fingerprint)
        return base(trustManager, sse)
    }

    fun capturing(trustManager: CapturingTrustManager): OkHttpClient = base(trustManager, sse = false)

    private fun base(trustManager: X509TrustManager, sse: Boolean): OkHttpClient {
        val builder = OkHttpClient.Builder()
            .sslSocketFactory(socketFactory(trustManager), trustManager)
            .connectionSpecs(listOf(ConnectionSpec.MODERN_TLS))
            .followRedirects(false)
            .followSslRedirects(false)
            .retryOnConnectionFailure(true)
            .connectTimeout(10, TimeUnit.SECONDS)
            .writeTimeout(15, TimeUnit.SECONDS)
            .callTimeout(if (sse) 0 else 30, TimeUnit.SECONDS)
            .addInterceptor { chain ->
                val request = chain.request()
                val builder = request.newBuilder()
                    .header("User-Agent", BuildConfig.USER_AGENT)
                if (request.header("Accept") == null) {
                    builder.header("Accept", "application/json")
                }
                chain.proceed(builder.build())
            }
        if (sse) {
            builder.readTimeout(60, TimeUnit.SECONDS)
        } else {
            builder.readTimeout(20, TimeUnit.SECONDS)
        }
        return builder.build()
    }

    private fun socketFactory(trustManager: X509TrustManager): SSLSocketFactory {
        val context = SSLContext.getInstance("TLS")
        context.init(null, arrayOf<TrustManager>(trustManager), SecureRandom())
        return context.socketFactory
    }
}
