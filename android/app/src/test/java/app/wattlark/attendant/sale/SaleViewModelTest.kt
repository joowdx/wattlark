package app.wattlark.attendant.sale

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.ItemKind.Dryer
import app.wattlark.attendant.api.ItemKind.Package
import app.wattlark.attendant.api.ItemKind.Product
import app.wattlark.attendant.api.ItemKind.Service
import app.wattlark.attendant.api.ItemKind.Washer
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.record
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.MadeTime
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.RecordState
import app.wattlark.attendant.records.entry
import app.wattlark.attendant.records.request
import app.wattlark.attendant.ui.components.Status
import app.wattlark.attendant.ui.sale.KindFilter
import app.wattlark.attendant.ui.sale.NewOrder
import app.wattlark.attendant.ui.sale.RecordedSale
import app.wattlark.attendant.ui.sale.SalePayment
import app.wattlark.attendant.ui.sale.SaleProblem
import app.wattlark.attendant.ui.sale.SaleViewModel
import app.wattlark.attendant.washAndDry
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.mapNotNull
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import mockwebserver3.MockResponse
import mockwebserver3.SocketEffect
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class SaleViewModelTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop
    private val server get() = shop.server

    @Before
    fun setUp() {
        shop = TestShop(folder.root)
    }

    @After
    fun tearDown() {
        shop.close()
    }

    @Test
    fun f028_as6_2_the_kinds_are_in_the_owners_order_and_the_bag_and_the_chosen_button_stay() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()
        sale.tap("wash")
        sale.filter(KindFilter.Wash)
        val bag = sale.state.value.lines

        shop.pricesAre(PackageShop.CATALOGUE.replace("\"machines\"", "\"kinds\":[\"package\",\"product\",\"service\",\"dryer\",\"washer\"],\"machines\""))
        val state = sale.state.first { it.filters[1] == KindFilter.Packages }

        assertEquals(listOf(KindFilter.All, KindFilter.Packages, KindFilter.Products, KindFilter.Services, KindFilter.Dry, KindFilter.Wash), state.filters)
        assertEquals(KindFilter.Wash to bag, state.filter to state.lines)
    }

    @Test
    fun f028_as6_2_the_items_on_sale_are_in_the_owners_order() = runTest(timeout = 20.seconds) {
        val sale = shop.selling()
        val usual = sale.state.value.sections

        suspend fun afterOrder(vararg kinds: String): List<List<ItemKind>> {
            val order = kinds.joinToString { "\"$it\"" }
            shop.pricesAre(PackageShop.CATALOGUE.replace("\"machines\"", "\"kinds\":[$order],\"machines\""))
            return sale.state.first { it.catalogue?.kinds?.map { kind -> kind.name.lowercase() } == kinds.toList() }.sections
        }

        assertEquals(listOf(listOf(Washer, Dryer), listOf(Package), listOf(Service), listOf(Product)), usual)
        assertEquals(
            listOf(listOf(Package), listOf(Product), listOf(Service), listOf(Dryer, Washer)),
            afterOrder("package", "product", "service", "dryer", "washer"),
        )
        assertEquals(
            listOf(listOf(Washer), listOf(Package), listOf(Dryer), listOf(Service), listOf(Product)),
            afterOrder("washer", "package", "dryer", "service", "product"),
        )
        sale.filter(KindFilter.Packages)
        assertEquals(listOf(listOf(Package)), sale.state.value.sections)
    }

    @Test
    fun f028_as6_4_a_shop_that_set_no_order_has_that_of_before() = runTest(timeout = 20.seconds) {
        val all = shop.selling().state.value.filters

        assertEquals(listOf(KindFilter.All, KindFilter.Wash, KindFilter.Dry, KindFilter.Packages, KindFilter.Services, KindFilter.Products), all)
    }

    @Test
    fun as1_5_a_sale_without_an_answer_is_kept_once_with_the_key_that_was_sent() = runTest(timeout = 20.seconds) {
        val sale = drafted()
        server.enqueue(MockResponse.Builder().onResponseStart(SocketEffect.ShutdownConnection).build())

        sale.confirm()
        sale.confirm()
        val recorded = sale.state.mapNotNull { it.recorded }.first()

        assertEquals(RecordedSale(7_500, kept = true, order = NewOrder(27, name = null, owedMinor = null)), recorded)
        val kept = shop.records.records.first().single()
        assertEquals(RecordState.Waiting, kept.state)
        assertEquals(kept.made.key, shop.taken("/records").record()["key"]!!.jsonPrimitive.content)
    }

    @Test
    fun as1_6_without_the_server_the_sale_is_kept_and_the_next_one_can_start() = runTest(timeout = 20.seconds) {
        val sale = drafted()
        server.close()

        sale.confirm()
        val state = sale.state.first { !it.busy && it.recorded != null }

        assertTrue(state.recorded!!.kept)
        assertTrue(state.lines.isEmpty())
        assertFalse(state.sheetOpen)
        assertNull(state.problem)
        assertEquals("the sachet is off the shelf", 21L, sale.state.first { it.unitsAreOwn }.catalogue!!.items.last().onHand)
        sale.tap(state.catalogue!!.items.last())
        assertTrue(sale.state.value.canConfirm)
    }

    @Test
    fun f013_as1_2_without_the_server_the_last_prices_and_machines_are_shown_with_their_time() = runTest(timeout = 20.seconds) {
        val before = drafted().state.value.catalogue
        server.close()
        val contact = launch { shop.container.keepContact() }

        val state = SaleViewModel(shop.container).state.first { it.offline && it.catalogue != null }

        assertEquals(before, state.catalogue)
        assertEquals(shop.container.cache.last(Answer.Prices)!!.receivedMs, state.pricesFromMs)
        assertNull("the bar says it", state.banner)
        contact.cancel()
    }

    @Test
    fun f013_a_stored_sale_is_recorded_as_before() = runTest(timeout = 20.seconds) {
        val sale = drafted()
        shop.answerRecords(RECORDED)

        sale.confirm()

        assertEquals(RecordedSale(7_500, kept = false, order = NewOrder(27, name = null, owedMinor = null)), sale.state.mapNotNull { it.recorded }.first())
        val request = shop.taken("/records")
        assertEquals("phone-token", request.headers["X-Wattlark-Phone"])
        assertEquals("sale", request.record()["kind"]!!.jsonPrimitive.content)
        assertEquals("shift1", request.record()["data"]!!.jsonObject["shift"]!!.jsonObject["id"]!!.jsonPrimitive.content)
        assertTrue(shop.records.records.first().isEmpty())
        assertEquals(listOf("sale1"), shop.container.cache.last(Answer.OpenShift("u1"))!!.value.sales.map { it.id })
    }

    @Test
    fun f010_as3_3_a_product_is_sold_until_none_is_left() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(CATALOGUE.replace("\"on_hand\":22", "\"on_hand\":2"))
        repeat(3) { sale.tap("soap") }

        val line = sale.state.value.lines.single()
        assertEquals(2L, line.quantity)
        assertNull("its card is off", sale.state.value.oneOf(line.item))
        assertFalse("and so is its plus", sale.state.value.hasOneMoreOf(line))
        sale.oneMore(line)
        assertEquals(2L, sale.state.value.lines.single().quantity)
    }

    @Test
    fun f010_as3_3_a_product_that_ran_out_meanwhile_is_not_recorded() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(CATALOGUE)
        repeat(3) { sale.tap("soap") }
        shop.pricesAre(CATALOGUE.replace("\"on_hand\":22", "\"on_hand\":2"))
        sale.state.first { it.item("soap").onHand == 2L }

        sale.confirm()

        assertEquals(SaleProblem.NotEnough(Shortage("Detergent", 2)), sale.state.value.problem)
        assertTrue(shop.records.records.first().isEmpty())
        sale.oneLess(sale.state.value.lines.single())
        assertNull("said until it is enough", sale.state.value.problem)
    }

    @Test
    fun f010_as3_3_the_servers_refusal_brings_the_units_of_now() = runTest(timeout = 20.seconds) {
        val sale = drafted()
        shop.answerRecords("""{"message":"No Detergent left.","code":"out_of_stock"}""", outcome = "refused")
        server.enqueue(apiResponse(200, CATALOGUE.replace("\"on_hand\":22", "\"on_hand\":0")))

        sale.confirm()
        val state = sale.state.first { it.problem != null }

        assertEquals(SaleProblem.Refused("No Detergent left."), state.problem)
        assertEquals(0L, sale.state.first { it.item("soap").onHand != 22L }.item("soap").onHand)
    }

    @Test
    fun f013_a_refused_sale_keeps_the_draft_and_nothing_else() = runTest(timeout = 20.seconds) {
        val sale = drafted()
        val lines = sale.state.value.lines
        shop.answerRecords("""{"message":"Used before.","code":"reference_used"}""", outcome = "refused")

        sale.confirm()
        val state = sale.state.first { it.problem != null }

        assertEquals(SaleProblem.Refused("Used before."), state.problem)
        assertEquals(lines, state.lines)
        assertTrue(shop.records.records.first().isEmpty())
    }

    @Test
    fun f013_a_full_tablet_keeps_the_draft_and_says_so() = runTest(timeout = 20.seconds) {
        val sale = drafted()
        val lines = sale.state.value.lines
        shop.records.disk.full = true

        sale.confirm()
        val state = sale.state.first { it.problem != null }

        assertEquals(SaleProblem.TabletFull, state.problem)
        assertEquals(lines, state.lines)
    }

    @Test
    fun f014_as1_1_a_sale_with_a_wash_makes_the_order_with_the_next_number() = runTest(timeout = 20.seconds) {
        val sale = drafted()
        server.close()

        sale.nameChanged(" Ana ")
        sale.confirm()
        val state = sale.state.first { it.recorded != null }

        assertEquals(NewOrder(27, "Ana", owedMinor = null), state.recorded!!.order)
        val kept = shop.records.records.first().single().entry() as Entry.SaleMade
        assertEquals(27L to "Ana", kept.number to kept.name)
        assertEquals("the next bag gets its own name", "", state.name)
    }

    @Test
    fun f014_as1_3_the_name_of_a_sale_that_was_emptied_is_not_on_the_next_one() = runTest(timeout = 20.seconds) {
        val sale = drafted()
        sale.nameChanged("Ana")
        sale.state.value.lines.forEach(sale::remove)

        sale.tap(sale.state.value.catalogue!!.items.first())

        assertEquals("", sale.state.value.name)
    }

    @Test
    fun f014_as8_1_a_sale_with_a_wash_can_be_recorded_to_be_paid_later() = runTest(timeout = 20.seconds) {
        val sale = drafted()
        server.close()

        sale.payLater()
        assertTrue(sale.state.value.payment.isLater)
        sale.confirm()
        val state = sale.state.first { it.recorded != null }

        assertEquals(NewOrder(27, null, owedMinor = state.recorded!!.totalMinor), state.recorded!!.order)
        assertEquals(Paid.Later, (shop.records.records.first().single().entry() as Entry.SaleMade).paid)
        assertTrue("the next sale begins with cash", state.payment.isCash)
    }

    @Test
    fun f021_as4_1_f021_as4_7_a_sale_of_only_a_tracked_service_takes_a_number_and_can_be_paid_later() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        server.close()
        sale.tap("shoes")
        sale.photos.back()
        sale.nameChanged("Rico")

        sale.payLater()
        sale.confirm()
        val recorded = sale.state.mapNotNull { it.recorded }.first()

        assertEquals("and nothing of it goes in a machine", NewOrder(27, "Rico", owedMinor = 25_000, laundry = false), recorded.order)
    }

    @Test
    fun f021_as4_6_a_service_that_is_not_tracked_makes_no_order() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.tap("ironing")

        assertFalse(sale.state.value.makesOrder)
    }

    @Test
    fun f014_as8_2_without_a_wash_or_dry_nothing_is_paid_later() = runTest(timeout = 20.seconds) {
        val sale = drafted()
        sale.payLater()

        sale.remove(sale.state.value.lines.first { it.item.id == "wash" })

        assertFalse(sale.state.value.makesOrder)
        assertTrue(sale.state.value.payment.isCash)
        sale.payLater()
        assertTrue("not offered, so not taken", sale.state.value.payment.isCash)
    }

    @Test
    fun f014_as1_5_products_alone_make_no_order() = runTest(timeout = 20.seconds) {
        val sale = drafted()
        sale.remove(sale.state.value.lines.first())
        server.close()

        assertFalse(sale.state.value.makesOrder)
        sale.confirm()

        assertNull(sale.state.first { it.recorded != null }.recorded!!.order)
        assertNull((shop.records.records.first().single().entry() as Entry.SaleMade).number)
    }

    @Test
    fun f014_as1_4_two_washes_are_one_line_of_one_order() = runTest(timeout = 20.seconds) {
        val sale = drafted()

        sale.tap(sale.state.value.catalogue!!.items.first())

        assertEquals(listOf(2L, 1L), sale.state.value.lines.map { it.quantity })
    }

    @Test
    fun f014_without_a_number_left_no_wash_is_sold() = runTest(timeout = 20.seconds) {
        shop.hasOpenShift()
        server.enqueue(apiResponse(200, CATALOGUE))
        val sale = SaleViewModel(shop.container)
        val (wash, soap) = sale.state.first { it.catalogue != null }.catalogue!!.items

        sale.tap(wash)
        sale.tap(soap)

        assertEquals(Status.NoNumbers, sale.state.value.banner)
        assertEquals(listOf("soap"), sale.state.value.lines.map { it.item.id })
        shop.hasNumbers(27)
        assertNull(sale.state.first { it.canAdd(wash) }.banner)
    }

    @Test
    fun f014_the_names_in_the_queue_are_offered_while_one_is_typed() = runTest(timeout = 20.seconds) {
        shop.hasInQueue(
            Order("o1", number = 11, name = "Ana Cruz", soldMs = 1_000, items = washAndDry(1, 0)),
            Order("o2", number = 12, name = "Ben", soldMs = 2_000, items = washAndDry(1, 0)),
        )
        val sale = drafted()

        assertEquals(emptyList<String>(), sale.state.value.offeredNames)
        sale.nameChanged("an")
        assertEquals(listOf("Ana Cruz"), sale.state.first { it.offeredNames.isNotEmpty() }.offeredNames)
        sale.nameChanged("Ana Cruz")
        assertEquals(emptyList<String>(), sale.state.value.offeredNames)
    }

    @Test
    fun f015_a_shop_with_only_cash_has_nothing_to_choose() = runTest(timeout = 20.seconds) {
        val payment = drafted().state.value.payment

        assertFalse(payment.hasChoice)
        assertTrue(payment.isComplete)
    }

    @Test
    fun f015_a_sale_by_a_method_names_the_version_on_screen_and_the_reference() = runTest(timeout = 20.seconds) {
        shop.methods = METHODS
        val sale = drafted()
        shop.answerRecords(RECORDED)
        val offered = sale.state.first { it.payment.hasChoice }.payment
        assertEquals(listOf("Card", "Maya"), offered.methods.map { it.name })

        sale.payBy("maya")
        assertFalse("it asks for the reference", sale.state.value.canConfirm)
        sale.referenceChanged(" G770077 ")
        sale.confirm()
        val after = sale.state.first { it.recorded != null }

        val data = shop.taken("/records").record()["data"]!!.jsonObject
        assertEquals("method", data["payment"]!!.jsonPrimitive.content)
        assertEquals("v3", data["version_id"]!!.jsonPrimitive.content)
        assertEquals("""{"number":"G770077","source":"typed"}""", data["reference"].toString())
        assertTrue("the next sale begins with cash", after.payment.isCash)
        assertEquals("", after.payment.reference)
    }

    @Test
    fun f015_a_method_that_asks_for_no_reference_is_sent_without_one() = runTest(timeout = 20.seconds) {
        shop.methods = METHODS
        val sale = drafted()
        shop.answerRecords(RECORDED)
        sale.state.first { it.payment.hasChoice }
        sale.payBy("maya")
        sale.referenceChanged("G770077")

        sale.payBy("card")
        sale.confirm()
        sale.state.first { it.recorded != null }

        assertEquals(setOf("shift", "lines", "payment", "version_id", "order_number"), shop.taken("/records").record()["data"]!!.jsonObject.keys)
    }

    @Test
    fun f015_without_the_server_the_last_methods_are_offered_and_the_sale_keeps_the_name() = runTest(timeout = 20.seconds) {
        shop.methods = METHODS
        val before = drafted()
        before.state.first { it.payment.hasChoice }
        server.close()

        val sale = SaleViewModel(shop.container)
        val soap = sale.state.first { it.catalogue != null && it.payment.hasChoice }.catalogue!!.items.last()
        sale.tap(soap)
        sale.payBy("card")
        sale.confirm()
        sale.state.first { it.recorded != null }

        val kept = shop.records.records.first().single().entry() as Entry.SaleMade
        assertEquals(Paid.By(Ref("card", "Card"), "v2"), kept.paid)
    }

    @Test
    fun f015_a_chosen_method_stays_as_it_was_when_it_was_chosen() {
        val card = PaymentMethod("card", "v2", "Card", asksReference = false)
        val chosen = SalePayment().offering(listOf(card)).by("card")

        assertEquals(card, chosen.offering(emptyList()).method)
        assertTrue(chosen.offering(emptyList()).isComplete)
        assertEquals("v2", chosen.offering(listOf(card.copy(versionId = "v3"))).method?.versionId)
        assertEquals("v3", chosen.offering(listOf(card.copy(versionId = "v3"))).by("card").method?.versionId)
    }

    @Test
    fun f015_a_method_deleted_while_it_is_chosen_stays_and_the_sale_names_its_version() = runTest(timeout = 20.seconds) {
        shop.methods = METHODS
        val sale = drafted()
        shop.answerRecords(RECORDED)
        sale.state.first { it.payment.hasChoice }
        sale.payBy("card")

        shop.methods = """{"revision":4,"methods":[]}"""
        shop.container.paymentMethods.refresh()
        val payment = sale.state.first { it.payment.methods.isEmpty() }.payment
        assertEquals("Card", payment.method?.name)
        assertTrue(sale.state.value.canConfirm)
        sale.confirm()
        sale.state.first { it.recorded != null }

        assertEquals("v2", shop.taken("/records").record()["data"]!!.jsonObject["version_id"]!!.jsonPrimitive.content)
    }

    @Test
    fun f021_as3_1_a_required_name_is_typed_before_the_sale_is_recorded() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        server.close()
        sale.tap("shoes")

        listOf("", "   ").forEach { name ->
            sale.nameChanged(name)
            sale.confirm()

            assertTrue(sale.state.value.problem is SaleProblem.NameNeeded)
            assertFalse(sale.state.value.busy)
        }
        assertTrue(shop.records.records.first().isEmpty())

        sale.nameChanged(" Ana ")
        sale.confirm()
        assertEquals("Ana", sale.state.mapNotNull { it.recorded }.first().order?.name)

        val kept = shop.records.records.first().single()
        val made = kept.entry() as Entry.SaleMade
        assertEquals(27L to "Ana", made.number to made.name)
        assertEquals("Ana", kept.request(MadeTime(1, certain = true)).name)
    }

    @Test
    fun f021_as3_1_a_required_name_is_typed_before_the_customer_pays_by_a_method() = runTest(timeout = 20.seconds) {
        shop.methods = METHODS
        val sale = shop.selling(SERVICES)
        sale.state.first { it.payment.hasChoice }
        sale.tap("shoes")

        sale.payBy("card")
        assertTrue(sale.state.value.problem is SaleProblem.NameNeeded)
        assertTrue(sale.state.value.payment.isCash)

        sale.nameChanged("Ana")
        sale.payBy("card")
        assertEquals("card" to null, sale.state.value.payment.method?.id to sale.state.value.problem)
    }

    @Test
    fun f021_as3_2_an_optional_name_may_be_left_out() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        server.close()
        sale.tap("wash")
        assertEquals(Asks.Optional, sale.state.value.asksName)

        sale.nameChanged("  ")
        sale.confirm()
        sale.state.first { it.recorded != null }

        assertNull((shop.records.records.first().single().entry() as Entry.SaleMade).name)
    }

    @Test
    fun f021_as3_3_a_name_that_is_not_asked_is_not_recorded() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        server.close()
        listOf("dry", "wash").forEach(sale::tap)
        sale.nameChanged("Ana")

        sale.remove(sale.state.value.lines.last())
        assertEquals(Asks.No, sale.state.value.asksName)
        sale.confirm()
        sale.state.first { it.recorded != null }

        assertNull("nobody saw it", (shop.records.records.first().single().entry() as Entry.SaleMade).name)
    }

    @Test
    fun f021_as3_4_the_strictest_line_decides_for_the_whole_sale() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        val asked = listOf("ironing", "wash", "shoes", "ironing").map {
            sale.tap(it)
            sale.photos.goOn()
            sale.state.value.asksName
        }

        assertEquals(listOf(Asks.No, Asks.Optional, Asks.Required, Asks.Required), asked)
    }

    @Test
    fun f021_as3_1_a_setting_changed_during_a_sale_does_not_change_a_line_that_is_there() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.tap("shoes")
        sale.photos.goOn()

        shop.pricesAre(SERVICES.replace("25000,$SHOES_ASK", "26000"))
        assertEquals(26_000L, sale.state.first { it.totalMinor != 25_000L }.totalMinor)

        assertEquals(Asks.Required, sale.state.value.asksName)
        sale.nameChanged("Ana")
        shop.answerRecords(RECORDED)
        sale.confirm()
        sale.state.first { it.recorded != null }
        val sent = shop.taken("/records").record()["data"]!!.jsonObject["lines"]
        assertEquals(ApiJson.decodeFromString<JsonElement>("""[{"item_id":"shoes","quantity":1,"shown_minor":26000,$SHOES_ASK}]"""), sent)

        sale.tap("shoes")
        assertEquals("the next sale asks as it is set now", Asks.No, sale.state.value.asksName)
    }

    /** A wash and a sachet, from a freshly loaded catalogue. */
    private suspend fun drafted(): SaleViewModel {
        shop.hasOpenShift()
        shop.hasNumbers(27, 28)
        server.enqueue(apiResponse(200, CATALOGUE))
        val sale = SaleViewModel(shop.container)
        val catalogue = sale.state.first { state -> state.catalogue?.items?.all { state.canAdd(it) } == true }.catalogue!!
        sale.tap(catalogue.items.first { it.id == "wash" })
        sale.tap(catalogue.items.first { it.id == "soap" })
        return sale
    }

    private companion object {
        const val METHODS = """{"revision":2,"methods":[
            {"id":"card","version_id":"v2","name":"Card","asks_reference":false},
            {"id":"maya","version_id":"v3","name":"Maya","asks_reference":true}]}"""
        const val SHOES_ASK = """"asks_photo":"optional","asks_name":"required","tracked":true"""
        const val SERVICES = """{"items":[
            {"id":"shoes","name":"Shoe cleaning","kind":"service","price_minor":25000,$SHOES_ASK},
            {"id":"ironing","name":"Ironing","kind":"service","price_minor":5000,"asks_photo":"no","asks_name":"no","tracked":false},
            {"id":"wash","name":"Regular wash","kind":"washer","price_minor":6000,"asks_name":"optional"},
            {"id":"dry","name":"Regular dry","kind":"dryer","price_minor":6000,"asks_name":"no"}
        ],"machines":[]}"""
        const val CATALOGUE = """{"items":[
            {"id":"wash","name":"Regular wash","kind":"washer","price_minor":6000,"asks_name":"optional"},
            {"id":"soap","name":"Detergent","kind":"product","price_minor":1500,"unit":"sachet","on_hand":22,"low":false,"below_zero":false}
        ],"machines":[{"id":"w1","name":"Washer 1","kind":"washer"}]}"""
        const val RECORDED = """{"id":"sale1","ts_ms":1765800000000,"payment":"cash","total_minor":7500,"state":"recorded",
            "lines":[
                {"item_id":"wash","item_name":"Regular wash","item_kind":"washer","quantity":1,"unit_price_minor":6000,"line_total_minor":6000},
                {"item_id":"soap","item_name":"Detergent","item_kind":"product","quantity":1,"unit_price_minor":1500,"line_total_minor":1500}
            ],"on_hand":{"soap":21}}"""
    }
}
