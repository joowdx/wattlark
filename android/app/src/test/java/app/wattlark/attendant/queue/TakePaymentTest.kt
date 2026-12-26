package app.wattlark.attendant.queue

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.LaterPayment
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.OrderRef
import app.wattlark.attendant.api.OrderSale
import app.wattlark.attendant.api.OrderVoid
import app.wattlark.attendant.api.PaymentReference
import app.wattlark.attendant.api.Queue
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.ReceiptDetails
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.ReferenceSource
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.pay.FoundNumber
import app.wattlark.attendant.pay.ReadReceipt
import app.wattlark.attendant.photos.ReceiptPhoto
import app.wattlark.attendant.record
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Entry.OrderMarked.Mark
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.data
import app.wattlark.attendant.records.entry
import app.wattlark.attendant.ui.queue.QueueProblem
import app.wattlark.attendant.ui.queue.QueueScreenState
import app.wattlark.attendant.ui.queue.QueueSheet
import app.wattlark.attendant.ui.queue.QueueViewModel
import app.wattlark.attendant.ui.sale.TakenReceipt
import app.wattlark.attendant.washAndDry
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.jsonPrimitive
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** Taking the money of an order that was sold to be paid later (014 US8). */
class TakePaymentTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop
    private lateinit var queue: QueueViewModel

    private val washing = order("o31", 31, QueueStep.PutIn to 2_000).copy(owedMinor = 14_000)
    private val packed = order("o32", 32, QueueStep.PutIn to 2_000, QueueStep.Packed to 3_000).copy(owedMinor = 14_000)
    private val paid = order("o33", 33, QueueStep.PutIn to 2_000)

    @Before
    fun setUp() {
        shop = TestShop(folder.root)
    }

    @After
    fun tearDown() {
        shop.close()
    }

    @Test
    fun f014_as8_3_the_full_amount_is_taken_in_cash_at_any_stage() = test {
        shop.server.close()
        queue.show(QueueSheet.Steps(washing.which))

        queue.takePayment()
        assertTrue("until a method is chosen", payment().payment.isCash)
        queue.take()
        val state = settled()

        assertEquals(Entry.OrderPaid(washing.which, 31, Which(id = "shift1"), Paid.Cash, 14_000), kept().single())
        assertNull(state.find(washing.which)?.order?.owedMinor)
        assertEquals("the order stays open", QueueSheet.Steps(washing.which), state.sheet)
    }

    @Test
    fun f014_as8_3_or_by_one_of_the_shops_methods() = test {
        shop.server.close()
        queue.show(QueueSheet.Steps(washing.which))
        queue.takePayment()

        queue.pay { by("maya") }
        assertFalse("it asks for the reference", payment().payment.isComplete)
        queue.take()
        assertEquals(emptyList<Entry>(), kept())
        queue.pay { copy(reference = "G770077") }
        queue.take()
        settled()

        val by = Paid.By(Ref("maya", "Maya"), "v3", PaymentReference("G770077", ReferenceSource.Typed))
        assertEquals(by, (kept().single() as Entry.OrderPaid).paid)
    }

    @Test
    fun f014_as8_5_a_ready_order_is_paid_and_released_in_one_go() = test {
        shop.server.close()
        queue.show(QueueSheet.Steps(packed.which))

        queue.release()
        assertEquals(Mark(QueueStep.Released), payment().release)
        assertEquals("asked first", emptyList<Entry>(), kept())
        queue.take()
        val state = queue.state.first { !it.busy && it.done != null }

        val (money, step) = kept()
        assertEquals(Paid.Cash, (money as Entry.OrderPaid).paid)
        assertEquals(listOf(Mark(QueueStep.Released)), (step as Entry.OrderMarked).steps)
        assertEquals(Stage.Released, state.find(packed.which)?.now?.stage)
        assertNull(state.sheet)
    }

    @Test
    fun f014_as8_6_an_early_release_asks_for_the_money_too() = test {
        shop.server.close()
        queue.show(QueueSheet.Release(washing.which))

        queue.releaseEarly("Customer in a hurry")
        assertEquals(Mark(QueueStep.Released, reason = "Customer in a hurry"), payment().release)
        assertEquals(emptyList<Entry>(), kept())
        queue.close()

        assertEquals(emptyList<Entry>(), kept())
    }

    @Test
    fun f014_the_payment_stays_when_the_release_behind_it_is_refused() = test {
        queue.show(QueueSheet.Steps(packed.which))
        queue.release()
        shop.answerInTurn("stored" to "{}", "refused" to """{"message":"Changed.","code":"order_changed"}""")

        queue.take()
        val state = queue.state.first { it.problem != null }

        assertEquals("payment", shop.taken("/records").record()["kind"]!!.jsonPrimitive.content)
        assertEquals("queue", shop.taken("/records").record()["kind"]!!.jsonPrimitive.content)
        assertEquals(QueueProblem.OrderChanged, state.problem)
        assertEquals(QueueSheet.Steps(packed.which), state.sheet)
    }

    @Test
    fun f014_a_lost_photo_is_said_also_when_the_release_is_refused() = test {
        queue.show(QueueSheet.Steps(packed.which))
        queue.release()
        val photo = ReceiptPhoto("the picture".toByteArray())
        queue.pay { by("maya").with(TakenReceipt(photo, ReadReceipt(listOf(FoundNumber("7012345678901", "Ref No.")), amountMinor = null))) }
        shop.answerInTurn("stored" to "{}", "refused" to """{"message":"Changed.","code":"order_changed"}""")
        folder.root.resolve("photos").writeText("in the way")

        queue.take()
        val state = queue.state.first { !it.busy && it.problem != null }

        assertEquals(QueueProblem.AndPhotoLost(QueueProblem.OrderChanged), state.problem)
    }

    @Test
    fun f014_an_order_voided_during_its_payment_is_not_called_paid() = test {
        queue.show(QueueSheet.Steps(washing.which))
        queue.takePayment()

        shop.hasInQueue(washing.copy(owedMinor = null, void = OrderVoid.Voided), packed, paid)
        val state = queue.state.first { it.problem != null }

        assertEquals(QueueProblem.OrderChanged, state.problem)
    }

    @Test
    fun f014_an_order_that_was_paid_already_says_so() = test {
        shop.answerRecords("""{"message":"Paid.","code":"already_paid"}""", outcome = "refused")
        queue.show(QueueSheet.Steps(washing.which))
        queue.takePayment()

        queue.take()
        val state = queue.state.first { it.problem != null }

        assertEquals(QueueProblem.AlreadyPaid, state.problem)
        assertEquals(QueueSheet.Steps(washing.which), state.sheet)
    }

    @Test
    fun f024_as8_6_what_is_added_on_another_tablet_closes_the_payment_of_the_old_amount() = test {
        queue.show(QueueSheet.Steps(washing.which))
        queue.takePayment()

        shop.hasInQueue(washing.adding(8_000), packed, paid)
        val state = queue.state.first { it.problem != null }

        assertEquals(QueueProblem.OrderChanged to QueueSheet.Steps(washing.which), state.problem to state.sheet)
        queue.takePayment()
        assertEquals(22_000L to listOf(Which(id = "sale-o31"), Which(id = "extra")), payment().owedMinor to payment().sales)
    }

    @Test
    fun f024_as8_6_the_same_amount_for_another_sale_is_another_payment() = test {
        queue.show(QueueSheet.Steps(washing.which))
        queue.takePayment()

        shop.hasInQueue(washing.adding(14_000, firstPaid = true), packed, paid)

        assertEquals(QueueProblem.OrderChanged, queue.state.first { it.problem != null }.problem)
    }

    @Test
    fun f024_as8_6_a_payment_stays_when_the_server_only_gave_its_sales_their_ids() = test {
        val waiting = washing.copy(owedMinor = 22_000, sales = listOf(OrderSale("k1", "k1", 14_000, paid = false), OrderSale("k2", "k2", 8_000, paid = false)))
        shop.hasInQueue(waiting, packed, paid)
        queue.state.first { it.find(washing.which)?.order?.owedMinor == 22_000L }
        queue.show(QueueSheet.Steps(washing.which))
        queue.takePayment()

        shop.hasInQueue(waiting.copy(name = "Bea", sales = waiting.sales.map { it.copy(id = "of-${it.key}") }), packed, paid)
        val state = queue.state.first { it.find(washing.which)?.order?.name == "Bea" }

        assertNull(state.problem)
        assertEquals(22_000L, payment().owedMinor)
    }

    @Test
    fun f024_as8_6_a_payment_that_is_not_what_is_owed_shows_the_order_as_it_is_now() = test {
        shop.answerRecords("""{"message":"Not owed.","errors":{"amount_minor":["Not owed."]}}""", outcome = "refused")
        shop.server.enqueue(apiResponse(200, ApiJson.encodeToString(Queue(2, listOf(washing.adding(8_000), packed, paid)))))
        queue.show(QueueSheet.Steps(washing.which))
        queue.takePayment()

        queue.take()
        val state = queue.state.first { !it.busy && it.problem != null }

        assertEquals(QueueProblem.OrderChanged to QueueSheet.Steps(washing.which), state.problem to state.sheet)
        assertEquals(22_000L, state.find(washing.which)?.order?.owedMinor)
    }

    @Test
    fun f014_as8_8_a_reference_used_on_this_tablet_is_said_before_the_payment_is_recorded() = test {
        shop.server.close()
        val soap = Entry.SaleMade.Line(Ref("soap", "Soap"), ItemKind.Product, quantity = 1, priceMinor = 6_000)
        val by = Paid.By(Ref("maya", "Maya"), "v3", PaymentReference("G770077", ReferenceSource.Typed))
        shop.container.record(Entry.SaleMade(Which(id = "shift1"), by, listOf(soap)))
        queue.show(QueueSheet.Steps(washing.which))
        queue.takePayment()
        queue.pay { by("maya").copy(reference = "G770077") }

        queue.take()
        val state = queue.state.first { it.problem != null }

        assertEquals(6_000L, (state.problem as QueueProblem.ReferenceUsed).used.totalMinor)
        assertTrue("the payment stays on screen", state.sheet is QueueSheet.Payment)
        assertEquals(1, kept().size)
    }

    @Test
    fun f014_a_payments_receipt_is_kept_with_it() = test {
        shop.server.close()
        queue.show(QueueSheet.Steps(washing.which))
        queue.takePayment()
        val photo = ReceiptPhoto("the picture".toByteArray())

        queue.pay { by("maya").with(TakenReceipt(photo, ReadReceipt(listOf(FoundNumber("7012345678901", "Ref No.")), amountMinor = null))) }
        queue.take()
        settled()

        val record = shop.records.records.first().single()
        val by = (record.entry() as Entry.OrderPaid).paid as Paid.By
        assertEquals(photo.sha256, by.photo?.sha256)
        assertEquals("7012345678901", by.reference?.number)
        assertEquals(1, shop.container.photos.kept.first().size)
    }

    @Test
    fun f026_as5_7_all_that_was_read_goes_with_an_orders_payment_too() = test {
        shop.server.close()
        queue.show(QueueSheet.Steps(washing.which))
        queue.takePayment()
        queue.pay { by("maya") }
        val photo = ReceiptPhoto("the picture".toByteArray())
        val read = ReadReceipt(listOf(FoundNumber("7AD1 40EC B92F", "Reference ID")), 14_000, ReceiptDetails(instapay = "305917", day = "2026-12-27"))

        queue.photographed(TakenReceipt(photo, read))
        queue.state.first { (it.sheet as QueueSheet.Payment).payment.receipt?.background != null }
        queue.take()
        settled()

        assertEquals(
            """{"sha256":"${photo.sha256}","amount_minor":14000,"receipt":{"reference":"7AD1 40EC B92F","instapay":"305917","day":"2026-12-27"}}""",
            kept().single().data()["photo"].toString(),
        )
    }

    @Test
    fun f014_without_a_shift_no_money_is_taken() = test(hasShift = false) {
        shop.server.close()
        queue.show(QueueSheet.Steps(washing.which))
        queue.takePayment()

        assertNull(queue.state.value.shift)
        queue.take()

        assertFalse(queue.state.value.busy)
        assertEquals(emptyList<Entry>(), kept())
    }

    @Test
    fun f014_fr037_a_void_is_asked_for_an_unpaid_order_and_for_one_paid_in_the_own_shift() = test {
        shop.server.close()
        val state = queue.state.value

        assertTrue("not paid, whoever sold it", state.mayAskVoid(state.find(washing.which)!!))
        assertFalse("paid, and not in this shift", state.mayAskVoid(state.find(paid.which)!!))
        shop.container.cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(SHIFT.copy(earlier = listOf(taken(paid))), through = 0))
        val with = queue.state.first { it.shift?.shift?.earlier?.isNotEmpty() == true }
        assertTrue("its money is in this shift", with.mayAskVoid(with.find(paid.which)!!))

        queue.show(QueueSheet.Void(washing.which))
        queue.requestVoid("Wrong items")
        val asked = settled()

        assertEquals(Entry.VoidAsked(Which(id = "sale-o31"), "Wrong items", washing.which), kept().single())
        val after = asked.find(washing.which)!!
        assertEquals(OrderVoid.Requested, after.order.void)
        assertFalse("once is enough", asked.mayAskVoid(after))
    }

    /** One wash, with these steps at their times. */
    private fun order(id: String, number: Long, vararg steps: Pair<QueueStep, Int>) = Order(
        id, saleId = "sale-$id", number = number, name = "Ana", soldMs = 1_000, items = washAndDry(1, 0),
        entries = steps.map { (step, ms) ->
            val putIn = step == QueueStep.PutIn
            OrderEntry("$id-$ms", "$id-$ms", step, Run(MachineKind.Washer, 1).takeIf { putIn }, Ref("w1", "Washer 1").takeIf { putIn }, tsMs = ms.toLong())
        },
        machines = emptyList(),
    )

    /** After another tablet sold more for it, to be paid later. */
    private fun Order.adding(minor: Long, firstPaid: Boolean = false): Order {
        val first = OrderSale("sale-$id", "key-$id", 14_000, paid = firstPaid)
        return copy(owedMinor = if (firstPaid) minor else 14_000 + minor, sales = listOf(first, OrderSale("extra", "key-extra", minor, paid = false)))
    }

    private fun taken(order: Order) = LaterPayment("p1", "k1", OrderRef(order.id, order.number), tsMs = 5_000, amountMinor = 14_000)

    private val Order.which get() = Which(id = id)

    private fun payment() = queue.state.value.sheet as QueueSheet.Payment

    private suspend fun kept(): List<Entry> = shop.records.records.first().mapNotNull { it.entry() }

    /** After what was tapped is recorded, with nothing asked any more. */
    private suspend fun settled(): QueueScreenState = queue.state.first { !it.busy && it.sheet !is QueueSheet.Payment && it.sheet !is QueueSheet.Void }

    private fun test(hasShift: Boolean = true, body: suspend TestScope.() -> Unit) = runTest(timeout = 20.seconds) {
        shop.container.clock.heard(1_000_000)
        shop.methods = METHODS
        shop.hasInQueue(washing, packed, paid)
        if (hasShift) shop.hasOpenShift()
        shop.container.paymentMethods.refresh()
        queue = QueueViewModel(shop.container)
        queue.state.first { it.orders.size == 3 && it.methods != null && (it.shift != null) == hasShift }
        body()
    }

    private companion object {
        val SHIFT = Shift("shift1", openedMs = 1_000, openedBy = Ref("u1", "Ana"), floatMinor = 50_000)
        const val METHODS = """{"revision":2,"methods":[
            {"id":"card","version_id":"v2","name":"Card","asks_reference":false},
            {"id":"maya","version_id":"v3","name":"Maya","asks_reference":true}]}"""
    }
}
