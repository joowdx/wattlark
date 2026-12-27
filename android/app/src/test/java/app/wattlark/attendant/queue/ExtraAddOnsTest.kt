package app.wattlark.attendant.queue

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.PackageLine
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.SoldAddOn
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.records.Entry.AddedToOrder.ToLine
import app.wattlark.attendant.records.Entry.SaleMade.AddOn
import app.wattlark.attendant.sale.AddOnShop
import app.wattlark.attendant.sale.NoRoom
import app.wattlark.attendant.sale.PackageChange
import app.wattlark.attendant.sale.VariantShop
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** What can be added to an order, and what of it is new (024 AS8-1 to AS8-3). */
class ExtraAddOnsTest {
    private val catalogue = catalogue(AddOnShop.CATALOGUE)
    private val soleBefore = SoldAddOn(1, "sole", "Sole Unyellowing", ItemKind.Service, 1)
    private val lacesBefore = SoldAddOn(1, "laces", "New laces", ItemKind.Product, 1)
    private val deep = SoldItem(ItemKind.Service, "Deep Cleaning", 2, itemId = "deep", line = 1, addOns = listOf(soleBefore, lacesBefore))
    private val order = Order(id = "o33", saleId = "s33", number = 33, soldMs = 1_000, items = listOf(deep), entries = emptyList())
    private val cleaning = Extended(ItemKind.Service, "Deep Cleaning")

    private fun catalogue(json: String) = ApiJson.decodeFromString<Catalogue>(json)

    private fun offered(id: String) = catalogue.items.first { it.id == id }

    private fun draft(of: Order = order, extended: Extended = cleaning) = of.draftOf(extended, catalogue)!!

    @Test
    fun f024_as8_1_only_what_offers_some_and_whose_line_is_known() {
        val wash = SoldItem(ItemKind.Washer, "Wash", 1, itemId = "wash", line = 2)

        assertNull(order.copy(items = listOf(wash)).draftOf(Extended(ItemKind.Washer, "Wash"), catalogue))
        assertNull("sold before an update", order.copy(items = listOf(deep.copy(line = null))).draftOf(cleaning, catalogue))
        assertNull("no longer in the price list", order.draftOf(cleaning, catalogue("""{"items":[],"machines":[]}""")))
        assertEquals(listOf("sole", "laces", "water", "rush"), draft().addOns.offered.map { it.id })
    }

    @Test
    fun f024_as8_2_what_it_has_is_said_and_one_only_is_not_taken_again() {
        val draft = draft()
        val sole = offered("sole")

        assertTrue(draft.had(sole, 1))
        assertFalse(draft.had(sole, 2))
        assertFalse("not all of them", draft.had(sole, null))
        assertEquals(emptyList<Int>(), draft.free(sole, 1))
        assertEquals(draft, draft.tapped(sole, 1))
        assertEquals("others can be more", listOf(1L, 0L), draft.tapped(offered("laces"), 1).each(offered("laces")).counts)
    }

    @Test
    fun f024_as8_2_for_all_it_goes_to_those_without_it() {
        val sole = offered("sole")

        val all = draft().tapped(sole, null)

        assertEquals(listOf(0L, 1L), all.each(sole).counts)
        assertEquals(2, all.have(sole))
        assertTrue(all.isNew(sole, null))
        assertEquals("and off again", listOf(0L, 0L), all.tapped(sole, null).each(sole).counts)
        assertEquals("what it had stays", 1, all.tapped(sole, null).have(sole))
    }

    @Test
    fun f028_as4_4_nothing_is_added_to_what_went_home() {
        val release = OrderEntry("r", "r", QueueStep.Released, tsMs = 2_000, things = listOf(shoe(1)))
        val left = order.copy(items = listOf(deep.copy(tracked = true, line = 1)), entries = listOf(release))

        assertEquals(listOf(2), left.draftOf(cleaning, catalogue, left.now(emptyList()))!!.places.map { it.number })
    }

    @Test
    fun f024_as8_3_only_the_new_ones_are_counted_and_recorded() {
        val laces = offered("laces")

        val draft = draft().tapped(offered("sole"), 2).tapped(laces, 1).more(laces, 1)

        assertEquals(15_000L + 2 * 8_000, draft.totalMinor)
        assertEquals(
            listOf(
                ToLine(1, "Deep Cleaning", AddOn(1, Ref("laces", "New laces"), ItemKind.Product, 2, 8_000)),
                ToLine(1, "Deep Cleaning", AddOn(2, Ref("sole", "Sole Unyellowing"), ItemKind.Service, 1, 15_000)),
            ),
            draft.toLines(),
        )
    }

    @Test
    fun f024_as8_3_single_items_of_several_lines_are_numbered_through() {
        val twice = order.copy(items = listOf(deep, deep.copy(quantity = 1, line = 3, addOns = emptyList())))

        val draft = draft(twice).tapped(offered("water"), 3)

        assertEquals(listOf(1 to 1, 1 to 2, 3 to 1), draft.places.map { it.line to it.piece })
        assertEquals(listOf(3 to 1), draft.toLines().map { it.line to it.addOn.piece })
    }

    @Test
    fun f024_as8_3_a_package_gets_them_as_a_whole() {
        val care = PackageLine(2, "care", 2)
        val parts = listOf(
            SoldItem(ItemKind.Service, "Shine", 2, "Shoe care", "shine", care, line = 2, part = 1, addOns = listOf(soleBefore.copy(piece = 2))),
            SoldItem(ItemKind.Service, "Fold", 1, "Shoe care", "fold", care, line = 2, part = 2),
        )

        val draft = draft(order.copy(items = parts), Extended(ItemKind.Package, "Shoe care"))

        assertEquals(listOf(false, true), draft.places.map { it.has("sole") })
        assertEquals(listOf(ToLine(2, "Shoe care", AddOn(1, Ref("sole", "Sole Unyellowing"), ItemKind.Service, 1, 15_000))), draft.tapped(offered("sole"), null).toLines())
    }

    @Test
    fun f024_as8_8_no_more_than_what_is_on_hand() {
        val laces = offered("laces")

        val three = draft().tapped(laces, null).more(laces, 1)

        assertEquals(3L, three.each(laces).total)
        assertEquals(NoRoom.OnHand, three.noRoomFor(laces, three.each(laces).more(1, false)))
        assertEquals(three, three.more(laces, 1))
    }

    @Test
    fun f024_as8_2_the_price_list_of_now_changes_what_was_taken() {
        val draft = draft().tapped(offered("sole"), 2).tapped(offered("water"), 1).tapped(offered("laces"), 1)

        val now = draft.now(order, catalogue(AddOnShop.CHANGED))!!

        assertEquals("the laces are One only now, and the first pair has them", listOf("sole"), now.addOns.taken.map { it.item.id })
        assertEquals(16_000L, now.totalMinor)
        assertTrue(PackageChange.AddOnPrice("Sole Unyellowing", 16_000, 15_000) in now.addOns.changes)
        assertTrue(PackageChange.AddOnGone("Water Repellent") in now.addOns.changes)
    }

    @Test
    fun f024_as8_2_what_another_tablet_added_meanwhile_is_not_taken_twice() {
        val sole = offered("sole")
        val both = order.copy(items = listOf(deep.copy(addOns = listOf(soleBefore, soleBefore.copy(piece = 2)))))

        val now = draft().tapped(sole, 2).now(both, catalogue)!!

        assertEquals(0L, now.totalMinor)
        assertTrue(now.had(sole, null))
    }

    @Test
    fun f024_as2_18_an_add_on_that_is_not_for_a_sold_variant_is_shown_but_not_offered() {
        val name = "Shoe Cleaning, Premium, White"
        val sold = order.copy(items = listOf(SoldItem(ItemKind.Service, name, 1, itemId = "premiumwhite", line = 1)))

        val addOns = sold.draftOf(Extended(ItemKind.Service, name), catalogue(VariantShop.CATALOGUE))!!.addOns

        assertEquals(listOf("sole"), addOns.offered.map { it.id })
        assertEquals(listOf("water" to listOf("Premium")), addOns.refused.map { it.item.id to it.values })
    }
}
