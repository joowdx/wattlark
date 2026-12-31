package app.wattlark.attendant.api

import kotlinx.serialization.json.Json
import okhttp3.HttpUrl
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.MultipartBody
import okhttp3.OkHttpClient
import okhttp3.RequestBody.Companion.toRequestBody
import okhttp3.ResponseBody
import retrofit2.Call
import retrofit2.Response
import retrofit2.Retrofit
import retrofit2.converter.kotlinx.serialization.asConverterFactory
import retrofit2.http.Body
import retrofit2.http.DELETE
import retrofit2.http.GET
import retrofit2.http.Header
import retrofit2.http.POST
import retrofit2.http.Path
import retrofit2.http.Streaming
import java.util.concurrent.TimeUnit

/** `/api/attendant/v1` (contracts/attendant-api.md). Wrap each call in [apiCall]. */
interface AttendantApi {

    @POST("enrolments")
    suspend fun enrol(@Body body: EnrolmentRequest): Response<Enrolment>

    @POST("sessions")
    suspend fun signIn(@Header(PHONE_HEADER) phoneToken: String, @Body body: SignInRequest): Response<SignIn>

    @POST("sessions/resumed")
    suspend fun resumeSession(@Header(PHONE_HEADER) phoneToken: String, @Body body: ResumeRequest): Response<SignIn>

    @DELETE("sessions/current")
    suspend fun signOut(): Response<Unit>

    @GET("me")
    suspend fun me(): Response<Me>

    @GET("catalogue")
    suspend fun catalogue(): Response<Catalogue>

    /** A WebP; only the [version] of the shop's present icon is there. */
    @GET("shop-icon/{version}")
    suspend fun shopIcon(@Path("version") version: String): Response<ResponseBody>

    /** Of what was sold (021); 404 when the server does not have it, or no longer. */
    @GET("service-photos/{photo}")
    suspend fun soldPhoto(@Path("photo") id: String): Response<ResponseBody>

    @GET("service-photos/{photo}/small")
    suspend fun smallSoldPhoto(@Path("photo") id: String): Response<ResponseBody>

    @GET("payment-methods")
    suspend fun paymentMethods(): Response<PaymentMethods>

    @GET("machine-states")
    suspend fun machineStates(): Response<MachineStatesAnswer>

    /** Every order in the queue, with or without a shift; like [machineStates] it does not count as use. */
    @GET("queue")
    suspend fun queue(): Response<Queue>

    @GET("released-orders")
    suspend fun releasedOrders(): Response<ReleasedOrders>

    /** Gives this tablet more numbers when it has few, and answers all it has not used. */
    @POST("order-numbers")
    suspend fun orderNumbers(@Header(PHONE_HEADER) phoneToken: String): Response<OrderNumberList>

    @POST("shifts")
    suspend fun openShift(@Body body: OpenShiftRequest): Response<Shift>

    @GET("shifts/current")
    suspend fun currentShift(): Response<Shift>

    @POST("shifts/current/closing")
    suspend fun closeShift(@Body body: CloseShiftRequest): Response<ShiftClosing>

    @POST("sales")
    suspend fun recordSale(@Body body: SaleRequest): Response<Sale>

    @POST("sales/{sale}/void-requests")
    suspend fun requestVoid(@Path("sale") saleId: String, @Body body: VoidRequestBody): Response<VoidRequest>

    /** A JPEG, only for the attendant of the sale while its shift is open. */
    @GET("sales/{sale}/receipt-photo")
    suspend fun receiptPhotoOf(@Path("sale") saleId: String): Response<ResponseBody>

    /** As [receiptPhotoOf], for money taken for an order later. */
    @GET("payments/{payment}/receipt-photo")
    suspend fun receiptPhotoOfPayment(@Path("payment") paymentId: String): Response<ResponseBody>

    @POST("stock-entries")
    suspend fun recordStock(@Body body: StockEntriesRequest): Response<StockEntries>

    @GET("stock")
    suspend fun stock(): Response<Stock>

    /** Works with nobody signed in, as [contact] does. */
    @POST("records")
    suspend fun sendRecords(@Header(PHONE_HEADER) phoneToken: String, @Body body: RecordsRequest): Response<RecordsAnswer>

    /** The picture of the receipt of a sale or a later payment, after its record; see [receiptPhoto]. */
    @POST("receipt-photos")
    suspend fun sendReceiptPhoto(@Header(PHONE_HEADER) phoneToken: String, @Body body: MultipartBody): Response<Unit>

    /** A picture of what was sold, after its sale's record; see [servicePhoto]. */
    @POST("service-photos")
    suspend fun sendServicePhoto(@Header(PHONE_HEADER) phoneToken: String, @Body body: MultipartBody): Response<Unit>

    @POST("contact")
    suspend fun contact(@Header(PHONE_HEADER) phoneToken: String, @Body body: ContactRequest): Response<Standing>

    /** Open to every app, also to one that is refused elsewhere. A 404 is a server from before it (031). */
    @GET("app")
    suspend fun app(): Response<AppAnswer>

    /** The app of the [version] on offer; not wrapped in [apiCall], so that it can be stopped. */
    @Streaming
    @GET("app/{version}")
    fun appPackage(@Path("version") version: String): Call<ResponseBody>

    companion object {
        const val APP_HEADER = "X-Wattlark-App"
        const val PHONE_HEADER = "X-Wattlark-Phone"

        /** The API root on the enrolled server, always over TLS. */
        fun baseUrl(host: String, port: Int): HttpUrl =
            HttpUrl.Builder().scheme("https").host(host).port(port).addPathSegments("api/attendant/v1/").build()

        /**
         * A client for the enrolled server: pinned TLS, the app version on every request, the
         * session bearer when there is one, and no automatic retry (submits reuse their key). Each answer's
         * time goes to [serverTime].
         */
        fun create(
            host: String,
            port: Int,
            pin: String,
            appVersion: Int,
            sessionToken: () -> String?,
            serverTime: (Long) -> Unit = {},
            readSeconds: Long = 10,
            client: OkHttpClient.Builder = OkHttpClient.Builder(),
        ): AttendantApi {
            val baseUrl = baseUrl(host, port)
            val http = PinnedTls.pin(client, baseUrl.host, pin)
                .connectTimeout(5, TimeUnit.SECONDS)
                .readTimeout(readSeconds, TimeUnit.SECONDS)
                .retryOnConnectionFailure(false)
                .addInterceptor { chain ->
                    val request = chain.request().newBuilder().header(APP_HEADER, appVersion.toString())
                    sessionToken()?.let { request.header("Authorization", "Bearer $it") }
                    chain.proceed(request.build())
                }
                .addInterceptor(ServerTime(serverTime))
                .addInterceptor(ApiVersionCheck())
                .build()
            return Retrofit.Builder()
                .baseUrl(baseUrl)
                .client(http)
                .addConverterFactory(ApiJson.asConverterFactory("application/json".toMediaType()))
                .build()
                .create(AttendantApi::class.java)
        }
    }
}

/** The body of `POST receipt-photos`: [key] is that of the sale's or payment's record, [text] what was read from the photo in UTF-8. */
fun receiptPhoto(key: String, jpeg: ByteArray, text: ByteArray? = null): MultipartBody = photoOf(key, "receipt.jpg", jpeg) {
    if (text != null) addFormDataPart("text", null, text.toRequestBody("text/plain; charset=utf-8".toMediaType()))
}

/** The body of `POST service-photos`: [key] is that of the sale's record. */
fun servicePhoto(key: String, jpeg: ByteArray): MultipartBody = photoOf(key, "service.jpg", jpeg)

private fun photoOf(key: String, name: String, jpeg: ByteArray, more: MultipartBody.Builder.() -> Unit = {}) = MultipartBody.Builder()
    .setType(MultipartBody.FORM)
    .addFormDataPart("key", key)
    .addFormDataPart("photo", name, jpeg.toRequestBody("image/jpeg".toMediaType()))
    .apply(more)
    .build()

val ApiJson = Json {
    ignoreUnknownKeys = true
    explicitNulls = false
}
