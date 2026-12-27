package app.wattlark.attendant.api

import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.put
import mockwebserver3.MockWebServer
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

class ApiResultTest {
    private val certificate = selfSigned()
    private lateinit var server: MockWebServer
    private lateinit var api: AttendantApi
    private var sessionToken: String? = null

    @Before
    fun startServer() {
        server = httpsServer(certificate)
        api = AttendantApi.create(HOST, server.port, certificate.pin(), appVersion = 7, sessionToken = { sessionToken })
    }

    @After
    fun stopServer() = server.close()

    @Test
    fun f028_contact_says_which_setup_the_shop_has() = runTest {
        server.enqueue(
            apiResponse(200, """{"through":44,"revoked":false,"sign_in":"live","session":"live","recording":true,"methods_revision":0,"setup_revision":7}"""),
        )

        val result = apiCall { api.contact("phone-token", ContactRequest(waiting = 0, onScreen = true, signInId = null)) } as ApiResult.Ok

        assertEquals(7L, result.value.setupRevision)
    }

    @Test
    fun f028_things_are_a_load_or_a_single_item_by_its_place() {
        val sent = """[{"run":"washer","no":1},{"line":2,"part":1,"piece":3,"sale_id":"s2"}]"""

        val things = ApiJson.decodeFromString<List<Thing>>(sent)

        assertEquals(listOf(Thing(Run(MachineKind.Washer, 1)), Thing(line = 2, part = 1, piece = 3, saleId = "s2")), things)
        assertEquals(sent, ApiJson.encodeToString(things))
    }

    @Test
    fun successWithApiVersionIsOk() = runTest {
        server.enqueue(apiResponse(200, STOCK))

        val result = apiCall { api.stock() }

        assertEquals(ApiResult.Ok(Stock(listOf(StockItem("i1", "Detergent", "sachet", 22, low = true, belowZero = false)))), result)
    }

    @Test
    fun missingApiVersionIsRefused() = runTest {
        server.enqueue(apiResponse(200, STOCK, apiVersion = null))

        val result = apiCall { api.stock() }

        assertTrue(result is ApiResult.UnsupportedApi)
    }

    @Test
    fun unknownApiVersionIsRefused() = runTest {
        server.enqueue(apiResponse(200, STOCK, apiVersion = "2"))

        val result = apiCall { api.stock() }

        assertTrue(result is ApiResult.UnsupportedApi)
    }

    @Test
    fun errorWithoutApiVersionIsRefusedToo() = runTest {
        server.enqueue(apiResponse(409, error("no_open_shift"), apiVersion = null))

        val result = apiCall { api.stock() }

        assertTrue(result is ApiResult.UnsupportedApi)
    }

    @Test
    fun everyContractCodeIsMapped() = runTest {
        val contract = listOf(
            401 to "no_session", 401 to "idle", 401 to "signed_out", 401 to "replaced", 401 to "shift_closed",
            401 to "disabled", 401 to "password_reset", 401 to "revoked", 401 to "not_enrolled",
            403 to "owner_account", 403 to "wrong_shop", 404 to "not_found",
            409 to "shift_open", 409 to "no_open_shift", 409 to "price_changed",
            409 to "reference_used", 409 to "void_live", 409 to "code_used", 409 to "code_expired",
            422 to "invalid", 429 to "throttled", 503 to "audit_broken",
            409 to "order_changed", 409 to "machine_taken", 422 to "step_not_possible", 422 to "runs_open",
            422 to "reason_needed", 409 to "not_paid", 409 to "already_released", 409 to "already_paid", 409 to "voided",
        )
        contract.forEach { (status, code) -> server.enqueue(apiResponse(status, error(code))) }

        contract.forEach { (status, code) ->
            val result = apiCall { api.me() } as ApiResult.Refused
            assertEquals(status, result.status)
            assertEquals(code, result.code.wire)
            assertEquals("Refused: $code", result.message)
        }
    }

    @Test
    fun unknownCodeIsKeptAsUnknown() = runTest {
        server.enqueue(apiResponse(409, error("something_new")))

        val result = apiCall { api.me() } as ApiResult.Refused

        assertEquals(ErrorCode.Unknown, result.code)
        assertEquals("Refused: something_new", result.message)
    }

    @Test
    fun fieldErrorsAreKept() = runTest {
        server.enqueue(
            apiResponse(422, """{"message":"Check the form","code":"invalid","errors":{"float_minor":["Must be 0 or more"]}}"""),
        )

        val result = apiCall { api.openShift(OpenShiftRequest(-1)) } as ApiResult.Refused

        assertEquals(ErrorCode.Invalid, result.code)
        assertEquals(mapOf("float_minor" to listOf("Must be 0 or more")), result.errors)
    }

    @Test
    fun priceChangedKeepsTheBody() = runTest {
        server.enqueue(
            apiResponse(409, """{"message":"Prices changed","code":"price_changed","items":[{"id":"i1","price_minor":1600}]}"""),
        )

        val result = apiCall { api.recordSale(sale()) } as ApiResult.Refused

        assertEquals(ErrorCode.PriceChanged, result.code)
        assertEquals(1, result.body!!["items"]!!.jsonArray.size)
    }

    @Test
    fun throttledKeepsRetryAfter() = runTest {
        server.enqueue(
            apiResponse(429, error("throttled")).newBuilder().addHeader("Retry-After", "42").build(),
        )

        val result = apiCall { api.signIn("phone", SignInRequest("ana", "secret")) } as ApiResult.Refused

        assertEquals(ErrorCode.Throttled, result.code)
        assertEquals(42L, result.retryAfterSeconds)
    }

    @Test
    fun upgradeRequiredIsAppOutdated() = runTest {
        server.enqueue(apiResponse(426, error("app_outdated")))

        assertEquals(ApiResult.AppOutdated, apiCall { api.me() })
    }

    @Test
    fun errorWithoutJsonBodyIsUnknown() = runTest {
        server.enqueue(apiResponse(500).newBuilder().body("<html>oops</html>").build())

        val result = apiCall { api.me() } as ApiResult.Refused

        assertEquals(500, result.status)
        assertEquals(ErrorCode.Unknown, result.code)
        assertNull(result.message)
    }

    @Test
    fun bodyOutsideTheContractIsRefused() = runTest {
        server.enqueue(apiResponse(200, """{"items":"not a list"}"""))

        assertTrue(apiCall { api.stock() } is ApiResult.UnsupportedApi)
    }

    @Test
    fun stoppedServerIsUnreachable() = runTest {
        server.close()

        assertTrue(apiCall { api.me() } is ApiResult.Unreachable)
    }

    @Test
    fun wrongPinIsUntrusted() = runTest {
        val other = AttendantApi.create(HOST, server.port, selfSigned().pin(), appVersion = 7, sessionToken = { null })

        assertTrue(apiCall { other.me() } is ApiResult.Untrusted)
    }

    @Test
    fun signOutNoContentIsOk() = runTest {
        server.enqueue(apiResponse(204))

        assertEquals(ApiResult.Ok(Unit), apiCallNoContent { api.signOut() })
    }

    @Test
    fun requestsCarryAppVersionBearerAndPhoneToken() = runTest {
        server.enqueue(apiResponse(201, """{"session_token":"s1","user":{"id":"u1","name":"Ana"},"idle_limit_ms":900000,
            "sign_in_id":"si1","sign_in_key":"k1"}"""))
        server.enqueue(apiResponse(200, STOCK))

        val signIn = apiCall { api.signIn("phone-token", SignInRequest("ana", "secret")) }
        sessionToken = (signIn as ApiResult.Ok).value.sessionToken
        apiCall { api.stock() }

        val first = server.takeRequest()
        assertEquals("/api/attendant/v1/sessions", first.url.encodedPath)
        assertEquals("7", first.headers[AttendantApi.APP_HEADER])
        assertEquals("phone-token", first.headers[AttendantApi.PHONE_HEADER])
        assertNull(first.headers["Authorization"])
        val second = server.takeRequest()
        assertEquals("7", second.headers[AttendantApi.APP_HEADER])
        assertEquals("Bearer s1", second.headers["Authorization"])
    }

    @Test
    fun f013_every_answer_gives_the_servers_time_also_a_refusal() = runTest {
        val heard = mutableListOf<Long>()
        val timed = AttendantApi.create(HOST, server.port, certificate.pin(), 7, { null }, heard::add)
        server.enqueue(apiResponse(200, STOCK).newBuilder().addHeader(NOW_HEADER, "1798084800000").build())
        server.enqueue(apiResponse(409, error("shift_open")).newBuilder().addHeader(NOW_HEADER, "1798084803000").build())
        server.enqueue(apiResponse(200, STOCK))

        repeat(3) { apiCall { timed.stock() } }

        assertEquals(listOf(1798084800000, 1798084803000), heard)
    }

    @Test
    fun f013_a_read_answer_names_the_last_record_it_includes() = runTest {
        server.enqueue(apiResponse(200, STOCK).newBuilder().addHeader(THROUGH_HEADER, "44").build())

        assertEquals(44L, (apiCall { api.stock() } as ApiResult.Ok).through)
    }

    @Test
    fun f013_contact_goes_out_with_the_tablets_token() = runTest {
        server.enqueue(
            apiResponse(200, """{"through":44,"revoked":false,"sign_in":"live","session":"signed_out","recording":true,"methods_revision":0}"""),
        )

        val result = apiCall { api.contact("phone-token", ContactRequest(waiting = 3, onScreen = true, signInId = null)) }

        assertEquals(ApiResult.Ok(Standing(44, revoked = false, "live", "signed_out", recording = true, methodsRevision = 0)), result)
        val request = server.takeRequest()
        assertEquals("/api/attendant/v1/contact", request.url.encodedPath)
        assertEquals("phone-token", request.headers[AttendantApi.PHONE_HEADER])
        assertEquals("""{"waiting":3,"on_screen":true}""", request.body!!.utf8())
    }

    @Test
    fun f013_records_go_out_as_the_contract_has_them() = runTest {
        server.enqueue(
            apiResponse(200, """{"results":[{"seq":45,"key":"k45","result":"held","body":{"reason":"unknown_price"}}],"through":45}"""),
        )
        val record = RecordRequest(45, "k45", RecordKind.ShiftOpen, "si1", "u1", 1798084800000, true, buildJsonObject { put("opening_float_minor", 50_000) })

        val answer = apiCall { api.sendRecords("phone-token", RecordsRequest(attended = false, listOf(record))) } as ApiResult.Ok

        assertEquals(RecordOutcome.Held, answer.value.results.single().result)
        assertEquals(45L, answer.value.through)
        val request = server.takeRequest()
        assertEquals("/api/attendant/v1/records", request.url.encodedPath)
        assertEquals("phone-token", request.headers[AttendantApi.PHONE_HEADER])
        assertEquals(
            """{"attended":false,"records":[{"seq":45,"key":"k45","kind":"shift_open","sign_in_id":"si1","attendant":"u1",""" +
                """"made_ms":1798084800000,"time_certain":true,"data":{"opening_float_minor":50000}}]}""",
            request.body!!.utf8(),
        )
    }

    @Test
    fun saleRequestOmitsAbsentFields() = runTest {
        server.enqueue(apiResponse(409, error("no_open_shift")))

        apiCall { api.recordSale(sale()) }

        val body = ApiJson.parseToJsonElement(server.takeRequest().body!!.utf8()).jsonObject
        assertEquals(setOf("submit_key", "payment", "lines"), body.keys)
        assertEquals(setOf("item_id", "quantity", "shown_minor"), body["lines"]!!.jsonArray[0].jsonObject.keys)
    }

    @Test
    fun f015_a_sale_by_a_method_names_its_version_and_its_reference() = runTest {
        server.enqueue(apiResponse(409, error("reference_used")))
        val paid = sale().copy(payment = Payment.Method, versionId = "v1", reference = PaymentReference("G-77", ReferenceSource.Typed))

        apiCall { api.recordSale(paid) }

        val body = ApiJson.parseToJsonElement(server.takeRequest().body!!.utf8()).jsonObject
        assertEquals(""""method"""", body["payment"].toString())
        assertEquals(""""v1"""", body["version_id"].toString())
        assertEquals("""{"number":"G-77","source":"typed"}""", body["reference"].toString())
    }

    @Test
    fun f015_the_methods_are_read_with_the_number_or_the_code_and_the_names_on_it() = runTest {
        server.enqueue(apiResponse(200, METHODS))

        val result = apiCall { api.paymentMethods() } as ApiResult.Ok

        assertEquals("/api/attendant/v1/payment-methods", server.takeRequest().url.encodedPath)
        assertEquals(
            PaymentMethods(
                revision = 7,
                methods = listOf(
                    PaymentMethod("card", "v2", "Card", asksReference = false, number = "0917 555 0123"),
                    PaymentMethod("maya", "v3", "Maya", asksReference = true, PaymentCode("0002", CodeKind.Business, "ANA R.", "Ana Reyes", takesAmount = true)),
                ),
            ),
            result.value,
        )
    }

    @Test
    fun f014_the_queue_is_read_as_the_contract_has_it() = runTest {
        server.enqueue(apiResponse(200, QUEUE))

        val result = apiCall { api.queue() } as ApiResult.Ok

        assertEquals("/api/attendant/v1/queue", server.takeRequest().url.encodedPath)
        val washer = Run(MachineKind.Washer, 1)
        assertEquals(
            Queue(
                revision = 12,
                orders = listOf(
                    Order(
                        id = "o1", saleId = "s9", key = "k1", number = 27, name = "Ana", soldMs = 1_000,
                        items = listOf(SoldItem(ItemKind.Washer, "Hot wash", 1), SoldItem(ItemKind.Dryer, "Dry", 1, inPackage = "Full", itemId = "dry", packageLine = PackageLine(1, "full", 2))),
                        owedMinor = 14_000, void = OrderVoid.Requested,
                        entries = listOf(OrderEntry("e1", "k2", QueueStep.PutIn, washer, Ref("w2", "Washer 2"), tsMs = 2_000)),
                        machines = listOf(Load(washer, "w2", LoadState.Finished, sinceMs = 3_000, again = false), Load(Run(MachineKind.Dryer, 1), "d3", sinceMs = 2_000, again = true)),
                    ),
                    Order(id = "o2", number = 28, soldMs = 1_500, items = listOf(SoldItem(ItemKind.Dryer, "Dry", 1))),
                ),
            ),
            result.value,
        )
    }

    @Test
    fun f014_the_released_orders_are_read_as_the_contract_has_them() = runTest {
        server.enqueue(apiResponse(200, RELEASED))

        val result = apiCall { api.releasedOrders() } as ApiResult.Ok

        assertEquals("/api/attendant/v1/released-orders", server.takeRequest().url.encodedPath)
        val released = OrderEntry("e9", "k9", QueueStep.Released, tsMs = 9_000, reason = "Wants it wet", by = "Ben")
        assertEquals(ReleasedOrders(3, listOf(Order(id = "o3", number = 5, soldMs = 1_000, items = listOf(SoldItem(ItemKind.Washer, "Wash", 1)), entries = listOf(released)))), result.value)
    }

    @Test
    fun f014_order_numbers_are_asked_for_with_the_tablets_token() = runTest {
        server.enqueue(apiResponse(200, """{"numbers":[9999,1,2]}"""))

        val result = apiCall { api.orderNumbers("phone-token") }

        assertEquals(ApiResult.Ok(OrderNumberList(listOf(9_999, 1, 2))), result)
        val request = server.takeRequest()
        assertEquals("POST", request.method)
        assertEquals("/api/attendant/v1/order-numbers", request.url.encodedPath)
        assertEquals("phone-token", request.headers[AttendantApi.PHONE_HEADER])
    }

    @Test
    fun f014_fr020_a_name_goes_out_beside_the_record_and_never_in_it() = runTest {
        server.enqueue(apiResponse(200, """{"results":[],"through":45}"""))
        val data = buildJsonObject { put("order_number", 27) }

        apiCall { api.sendRecords("phone-token", RecordsRequest(false, listOf(RecordRequest(45, "k45", RecordKind.Queue, "si1", "u1", 1, true, data, name = "Ana")))) }

        assertEquals(
            """{"attended":false,"records":[{"seq":45,"key":"k45","kind":"queue","sign_in_id":"si1","attendant":"u1",""" +
                """"made_ms":1,"time_certain":true,"data":{"order_number":27},"name":"Ana"}]}""",
            server.takeRequest().body!!.utf8(),
        )
    }

    @Test
    fun f014_as8_7_a_shift_is_read_with_the_money_for_earlier_orders_and_what_is_not_paid() = runTest {
        server.enqueue(apiResponse(200, SHIFT))

        val shift = (apiCall { api.currentShift() } as ApiResult.Ok).value

        assertEquals(listOf(UnpaidOrder(OrderRef("o2", 28), 6_000)), shift.notPaid)
        val payment = LaterPayment("p1", "k1", OrderRef("o1", 27), tsMs = 5, amountMinor = 14_000, method = Ref("m1", "Maya"), reference = "R1", photo = PhotoState.Here, undo = UndoState.Requested)
        assertEquals(listOf(payment), shift.earlier)
        val sale = shift.sales.single()
        assertEquals(Triple(Payment.Later, PaidWhen.Later, OrderRef("o3", 29)), Triple(sale.payment, sale.paid, sale.order))
        assertEquals(LaterPayment("p2", "k2", OrderRef("o3", 29), tsMs = 6, amountMinor = 6_000), sale.taken)
    }

    private fun error(code: String) = """{"message":"Refused: $code","code":"$code"}"""

    private fun sale() = SaleRequest(
        submitKey = "0b6f3c1e-7a51-4d2c-9a43-5c1f0e8d2b77",
        payment = Payment.Cash,
        lines = listOf(SaleLineRequest(itemId = "i1", quantity = 2, shownMinor = 1500)),
    )

    private companion object {
        const val METHODS = """{"revision":7,"methods":[
            {"id":"card","version_id":"v2","name":"Card","asks_reference":false,"number":"0917 555 0123"},
            {"id":"maya","version_id":"v3","name":"Maya","asks_reference":true,
                "code":{"content":"0002","kind":"business","account_name":"ANA R.","full_name":"Ana Reyes","takes_amount":true}}]}"""
        const val QUEUE = """{"revision":12,"orders":[
            {"id":"o1","sale_id":"s9","key":"k1","number":27,"name":"Ana","sold_ms":1000,
                "items":[{"kind":"washer","name":"Hot wash","quantity":1},{"kind":"dryer","name":"Dry","quantity":1,"package":"Full","item_id":"dry","package_line":{"line_no":1,"item_id":"full","quantity":2}}],"owed_minor":14000,"void":"requested",
                "entries":[{"id":"e1","key":"k2","step":"put_in","run":{"kind":"washer","no":1},"machine":{"id":"w2","name":"Washer 2"},"ts_ms":2000}],
                "machines":[{"run":{"kind":"washer","no":1},"id":"w2","state":"finished","since_ms":3000,"again":false},{"run":{"kind":"dryer","no":1},"id":"d3","since_ms":2000,"again":true}]},
            {"id":"o2","number":28,"sold_ms":1500,"items":[{"kind":"dryer","name":"Dry","quantity":1}],"entries":[]}]}"""
        const val RELEASED = """{"released_revision":3,"orders":[
            {"id":"o3","number":5,"sold_ms":1000,"items":[{"kind":"washer","name":"Wash","quantity":1}],
                "entries":[{"id":"e9","key":"k9","step":"released","ts_ms":9000,"reason":"Wants it wet","by":"Ben"}]}]}"""
        const val SHIFT = """{"id":"s1","opened_ms":1,"opened_by":{"id":"u1","name":"Ana"},"float_minor":0,
            "sales":[{"id":"o3","ts_ms":2,"payment":"later","paid":"later","total_minor":6000,"state":"recorded","lines":[],
                "order":{"id":"o3","number":29},
                "taken":{"id":"p2","key":"k2","order":{"id":"o3","number":29},"ts_ms":6,"amount_minor":6000}}],
            "not_paid":[{"order":{"id":"o2","number":28},"total_minor":6000}],
            "earlier":[{"id":"p1","key":"k1","order":{"id":"o1","number":27},"ts_ms":5,"amount_minor":14000,
                "method":{"id":"m1","name":"Maya"},"reference":"R1","photo":"here","undo":"requested"}]}"""
        const val STOCK = """{"items":[{"id":"i1","name":"Detergent","unit":"sachet","on_hand":22,"low":true,"below_zero":false}]}"""
    }
}
