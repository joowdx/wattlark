package app.wattlark.attendant.shift

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.AddsTo
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ExtraAddOn
import app.wattlark.attendant.api.ExtraSale
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.OrderRef
import app.wattlark.attendant.api.PaidWhen
import app.wattlark.attendant.api.Payment
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.api.SaleLine
import app.wattlark.attendant.api.SaleState
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.api.UnpaidOrder
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.laterMinor
import app.wattlark.attendant.ui.shift.ShiftSheet
import app.wattlark.attendant.ui.shift.ShiftView
import app.wattlark.attendant.ui.shift.ShiftViewModel
import app.wattlark.attendant.ui.shift.SoldSale
import app.wattlark.attendant.ui.shift.mosaicTiles
import app.wattlark.attendant.ui.shift.words
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.mapNotNull
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** What the Shift tab says of a sale that added to an order, and of the sale that it added to (024 US8). */
class ExtraSaleSheetTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop
    private val container get() = shop.container

    @Before
    fun setUp() = runTest {
        shop = TestShop(folder.root)
        container.cache.keep(Answer.ThisShop, ApiResult.Ok(Shop("s1", "Main St", "PHP", "Asia/Manila"), through = 0))
        shop.server.close()
    }

    @After
    fun tearDown() = shop.close()

    @Test
    fun f024_as8_5_an_extra_sale_names_its_order_and_shows_what_was_added() = runTest(timeout = 20.seconds) {
        shop.hasInQueue(ApiJson.decodeFromString("""{"id":"o33","number":33,"name":"Mira","sold_ms":5000,"items":[],"machines":[]}"""))

        val sold = sheetOf(EXTRA, SHIFT.copy(sales = listOf(EXTRA, CLEANED)))

        assertEquals(OrderRef("o33", 33) to "Mira", sold.addsTo to sold.bagName)
        assertEquals("the button to it", Which(id = "o33"), sold.openOrder)
        assertEquals(EXTRA.addOns, sold.addOns)
        assertEquals("they are not among its lines", emptyList<SaleLine>(), sold.lines)
    }

    @Test
    fun f024_as8_5_no_button_to_an_order_that_the_tablet_does_not_have() = runTest(timeout = 20.seconds) {
        val sold = sheetOf(EXTRA, SHIFT.copy(sales = listOf(EXTRA)))

        assertEquals(OrderRef("o33", 33), sold.addsTo)
        assertNull(sold.openOrder)
    }

    @Test
    fun f024_as8_5_the_first_sale_lists_those_that_added_to_it_each_once() = runTest(timeout = 20.seconds) {
        val elsewhere = ExtraSale("other", tsMs = 9_000, totalMinor = 5_000)
        val first = CLEANED.copy(orderAdditions = listOf(elsewhere, ExtraSale(EXTRA.id, EXTRA.tsMs, EXTRA.totalMinor)))
        val justMade = EXTRA.copy(id = "sale3", tsMs = 10_000, totalMinor = 8_000)

        val sold = sheetOf(first, SHIFT.copy(sales = listOf(justMade, EXTRA, first)))

        assertEquals(listOf("sale2" to 23_000L, "other" to 5_000L, "sale3" to 8_000L), sold.addedLater.map { it.id to it.totalMinor })
        assertNull("it made the order", sold.addsTo)
    }

    @Test
    fun f024_as8_5_a_row_is_named_after_what_was_added() {
        assertEquals("Sole Unyellowing, New laces ×2", EXTRA.words)
        assertEquals(listOf(ItemKind.Service to "sole", ItemKind.Product to "laces"), mosaicTiles(listOf(EXTRA)).take(2))
    }

    @Test
    fun f024_as8_6_an_order_that_owes_only_what_was_added_opens_that_sale() = runTest(timeout = 20.seconds) {
        val owed = EXTRA.copy(payment = Payment.Later, paid = PaidWhen.NotPaid)
        val unpaid = UnpaidOrder(OrderRef("o33", 33), owed.totalMinor)

        val shift = opened(SHIFT.copy(sales = listOf(owed, CLEANED), notPaid = listOf(unpaid)))

        assertEquals(owed.addOns, shift.sold { showSold(unpaid) }.addOns)
    }

    @Test
    fun f024_as8_6_an_order_that_owes_both_opens_its_first_sale() = runTest(timeout = 20.seconds) {
        fun Sale.owed() = copy(payment = Payment.Later, paid = PaidWhen.NotPaid)
        val unpaid = UnpaidOrder(OrderRef("o33", 33), CLEANED.totalMinor + EXTRA.totalMinor)

        val shift = opened(SHIFT.copy(sales = listOf(EXTRA.owed(), CLEANED.owed()), notPaid = listOf(unpaid)))

        assertEquals(CLEANED.lines, shift.sold { showSold(unpaid) }.lines)
    }

    @Test
    fun f024_as8_9_a_void_of_the_first_sale_says_what_goes_with_it() {
        val voided = EXTRA.copy(id = "sale3", state = SaleState.Voided)
        val first = CLEANED.copy(orderAdditions = listOf(ExtraSale("gone", 9_000, 5_000, voided = true), ExtraSale("sale3", 9_000, 23_000)))
        val shift = SHIFT.copy(sales = listOf(voided, EXTRA, first))

        assertEquals("only what still counts", EXTRA.totalMinor, shift.laterMinor(first))
        assertEquals("an extra sale takes nothing along", 0L, shift.laterMinor(EXTRA))
        assertEquals("nor does one without an order", 0L, shift.laterMinor(CLEANED.copy(order = null)))
    }

    private suspend fun sheetOf(sale: Sale, shift: Shift): SoldSale = opened(shift).sold { showSold(sale) }

    private suspend fun opened(shift: Shift): ShiftViewModel {
        container.cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(shift, through = 0))
        return ShiftViewModel(container).also { shown -> shown.state.mapNotNull { it.view as? ShiftView.Open }.first() }
    }

    private suspend fun ShiftViewModel.sold(tap: ShiftViewModel.() -> Unit): SoldSale {
        tap()
        return state.mapNotNull { (it.sheet as? ShiftSheet.Sold)?.sold }.first()
    }

    private companion object {
        val SHIFT = Shift("shift1", openedMs = 1_000, openedBy = Ref("u1", "Ana"), floatMinor = 50_000)
        val CLEANED = Sale(
            "sale1", 5_000, Payment.Cash, totalMinor = 59_800, state = SaleState.Recorded, recordedBy = "Ana", order = OrderRef("o33", 33),
            lines = listOf(SaleLine("deep", "Deep Cleaning", ItemKind.Service, 2, 29_900, 59_800, tracked = true)),
        )
        val EXTRA = Sale(
            "sale2", 7_000, Payment.Cash, totalMinor = 23_000, state = SaleState.Recorded, recordedBy = "Ana", addsTo = AddsTo("o33", 33, "sale1"),
            addOns = listOf(
                ExtraAddOn(1, "Deep Cleaning", 1, "sole", "Sole Unyellowing", ItemKind.Service, 1, 15_000),
                ExtraAddOn(1, "Deep Cleaning", 1, "laces", "New laces", ItemKind.Product, 1, 4_000),
                ExtraAddOn(1, "Deep Cleaning", 2, "laces", "New laces", ItemKind.Product, 1, 4_000),
            ),
        )
    }
}
