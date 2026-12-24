package app.wattlark.attendant.pay

import app.wattlark.attendant.api.ApiJson
import java.io.File
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

/** The made-up codes that the server's tests use too, with their text for some amounts (015 research R8). */
object PaymentExamples {
    @Serializable
    data class Example(
        val what: String,
        val content: String,
        @SerialName("account_name") val accountName: String? = null,
        @SerialName("with_amount") val withAmount: Map<Long, String>,
    )

    @Serializable
    private data class Examples(val codes: List<Example>)

    val all: List<Example> = Json(ApiJson) { ignoreUnknownKeys = true }
        .decodeFromString(Examples.serializer(), File("../../tests/fixtures/payment_qr.json").readText()).codes

    val personal = all.first { it.what == "personal, hidden name" }
}
