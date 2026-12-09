package dev.hostmetrics.app.net

import dev.hostmetrics.app.data.model.ProblemDetails
import java.io.IOException
import java.net.SocketTimeoutException
import java.net.UnknownHostException
import javax.net.ssl.SSLException

enum class ApiErrorKind {
    NOT_HTTPS,
    INVALID_URL,
    UNAUTHORIZED,
    FORBIDDEN,
    NOT_FOUND,
    RATE_LIMITED,
    UNAVAILABLE,
    PROBLEM,
    PINNING_MISMATCH,
    TLS,
    NETWORK,
    PROTOCOL,
}

/**
 * One transport-independent error shape. Messages are safe to show: they never
 * contain the bearer token and never include certificate contents.
 */
class ApiException(
    val kind: ApiErrorKind,
    val status: Int? = null,
    val title: String? = null,
    val detail: String? = null,
    val requestId: String? = null,
    val retryAfterSeconds: Long? = null,
    cause: Throwable? = null,
) : IOException(detail ?: title ?: kind.name, cause)

fun ApiException.isAuthFailure(): Boolean =
    kind == ApiErrorKind.UNAUTHORIZED || kind == ApiErrorKind.FORBIDDEN

fun Throwable.toApiException(): ApiException {
    if (this is ApiException) return this
    var current: Throwable? = this
    while (current != null) {
        when (current) {
            is PinMismatchException -> return ApiException(
                ApiErrorKind.PINNING_MISMATCH,
                cause = this,
            )
            is SSLException -> return ApiException(
                ApiErrorKind.TLS,
                cause = this,
            )
            is UnknownHostException -> return ApiException(
                ApiErrorKind.NETWORK,
                detail = "unknown host",
                cause = this,
            )
            is SocketTimeoutException -> return ApiException(
                ApiErrorKind.NETWORK,
                detail = "timeout",
                cause = this,
            )
            else -> Unit
        }
        current = current.cause
    }
    return ApiException(ApiErrorKind.NETWORK, cause = this)
}

internal fun problemFrom(
    status: Int,
    headers: okhttp3.Headers,
    body: String,
    json: kotlinx.serialization.json.Json,
): ProblemDetails {
    val parsed = runCatching {
        json.decodeFromString<ProblemDetails>(body)
    }.getOrNull()
    return parsed ?: ProblemDetails(
        title = defaultTitle(status),
        status = status,
        detail = body.take(300),
    )
}

internal fun defaultTitle(status: Int): String = when (status) {
    400 -> "Bad request"
    401 -> "Unauthorized"
    403 -> "Forbidden"
    404 -> "Not found"
    405 -> "Method not allowed"
    413 -> "Payload too large"
    415 -> "Unsupported media type"
    429 -> "Too many requests"
    500 -> "Internal server error"
    503 -> "Service unavailable"
    else -> "HTTP $status"
}

internal fun apiException(
    status: Int,
    headers: okhttp3.Headers,
    body: String,
    json: kotlinx.serialization.json.Json,
): ApiException {
    val problem = problemFrom(status, headers, body, json)
    val kind = when (status) {
        401 -> ApiErrorKind.UNAUTHORIZED
        403 -> ApiErrorKind.FORBIDDEN
        404 -> ApiErrorKind.NOT_FOUND
        429 -> ApiErrorKind.RATE_LIMITED
        503 -> ApiErrorKind.UNAVAILABLE
        else -> ApiErrorKind.PROBLEM
    }
    val retryAfter = headers["retry-after"]?.toLongOrNull()
    return ApiException(
        kind = kind,
        status = status,
        title = problem.title,
        detail = problem.detail.take(500),
        requestId = problem.requestId,
        retryAfterSeconds = retryAfter,
    )
}
