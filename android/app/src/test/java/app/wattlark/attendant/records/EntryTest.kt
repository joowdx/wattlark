package app.wattlark.attendant.records

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.PhotoNote
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.ReceiptDetails
import app.wattlark.attendant.api.ReceiptStanding
import app.wattlark.attendant.api.RecordKind
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.Running
import app.wattlark.attendant.api.Thing
import kotlinx.serialization.json.JsonElement
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** What the records of 014 send: its contracts/attendant-api.md "POST /records". */
class EntryTest {
    private val dry = Run(MachineKind.Dryer, 1)

    private val shoe = Entry.SaleMade.Line(Ref("shoe", "Shoe Cleaning"), ItemKind.Service, 1, 25_000, tracked = true, queueId = "shoes")
    private val sole = Entry.SaleMade.AddOn(piece = 1, Ref("sole", "Sole Unyellowing"), ItemKind.Service, 1, 15_000, tracked = true, queueId = "soles")

    @Test
    fun f028_record_of_a_sale_says_the_queue_of_each_line_part_and_add_on() {
        val iron = Entry.SaleMade.Part(Ref("iron", "Ironing"), ItemKind.Service, quantity = 2, tracked = true, queueId = "ironing")
        val full = Entry.SaleMade.Line(Ref("full", "Full"), ItemKind.Package, 1, 18_000, listOf(iron))

        assertSends(
            RecordKind.Sale,
            """{"shift":{"id":"shift1"},"lines":[
                {"item_id":"shoe","quantity":1,"shown_minor":25000,"tracked":true,"queue_id":"shoes","add_ons":[
                    {"piece":1,"item_id":"sole","quantity":1,"shown_minor":15000,"tracked":true,"queue_id":"soles"}]},
                {"item_id":"full","quantity":1,"shown_minor":18000,"parts":[{"item_id":"iron","quantity":2,"tracked":true,"queue_id":"ironing"}]}
                ],"payment":"cash","order_number":27}""",
            Entry.SaleMade(Which(id = "shift1"), Paid.Cash, listOf(shoe.copy(addOns = listOf(sole)), full), number = 27),
        )
    }

    @Test
    fun f028_record_of_an_extra_sale_says_the_queue_of_each_add_on() = assertSends(
        RecordKind.Sale,
        """{"shift":{"id":"shift1"},"order":{"id":"o1"},"payment":"later","add_ons":[
            {"line":1,"piece":1,"item_id":"sole","quantity":1,"shown_minor":15000,"tracked":true,"queue_id":"soles"}]}""",
        Entry.AddedToOrder(Which(id = "shift1"), Paid.Later, Which(id = "o1"), 33, listOf(Entry.AddedToOrder.ToLine(1, "Shoe Cleaning", sole))),
    )

    @Test
    fun f028_record_of_a_mark_says_the_queue_the_steps_and_the_things() {
        val second = listOf(Thing(line = 1, piece = 2))

        assertSends(
            RecordKind.Queue,
            """{"order":{"id":"o1"},"after":"e9","steps":[
                {"step":"started","queue_id":"q","from_step_id":"a","to_step_id":"b","things":[{"line":1,"piece":2}]},
                {"step":"finished","queue_id":"q","from_step_id":"b","things":[{"line":1,"piece":2}]},
                {"step":"released","things":[{"line":1,"piece":2},{"run":"washer","no":1}],"reason":"In a hurry"}]}""",
            Entry.OrderMarked(
                Which(id = "o1"),
                after = "e9",
                listOf(
                    Entry.OrderMarked.Mark(QueueStep.Started, queueId = "q", fromStepId = "a", toStepId = "b", stepName = "Cleaning", things = second),
                    Entry.OrderMarked.Mark(QueueStep.Finished, queueId = "q", fromStepId = "b", stepName = "Ready", things = second),
                    Entry.OrderMarked.Mark(QueueStep.Released, reason = "In a hurry", things = second + Thing(Run(MachineKind.Washer, 1))),
                ),
            ),
        )
    }

    @Test
    fun f028_record_of_an_undo_says_of_which_things() = assertSends(
        RecordKind.Queue,
        """{"order":{"id":"o1"},"after":"e9","steps":[{"step":"undo","undoes":{"id":"e9"},"things":[{"line":1,"piece":2}]}]}""",
        Entry.StepUndone(Which(id = "o1"), after = "e9", undoes = Which(id = "e9"), things = listOf(Thing(line = 1, piece = 2))),
    )

    @Test
    fun f014_record_of_a_sale_has_its_number_in_the_data_and_the_name_beside_it() {
        val sold = Entry.SaleMade(
            Which(id = "shift1"),
            Paid.Later,
            listOf(Entry.SaleMade.Line(Ref("wash", "Regular wash"), ItemKind.Washer, 1, 7_000)),
            number = 27,
            name = "Ana",
        )

        assertSends(
            RecordKind.Sale,
            """{"shift":{"id":"shift1"},"lines":[{"item_id":"wash","quantity":1,"shown_minor":7000}],"payment":"later","order_number":27}""",
            sold,
        )
        assertEquals("Ana", sold.request().name)
    }

    @Test
    fun f024_as8_4_record_of_an_extra_sale_names_the_order_and_the_lines_of_its_first_sale() {
        val sole = Entry.SaleMade.AddOn(piece = 2, Ref("sole", "Sole Unyellowing"), ItemKind.Service, 1, 15_000, tracked = true)

        assertSends(
            RecordKind.Sale,
            """{"shift":{"id":"shift1"},"order":{"key":"sale-key"},"payment":"later",
                "add_ons":[{"line":1,"piece":2,"item_id":"sole","quantity":1,"shown_minor":15000,"tracked":true}]}""",
            Entry.AddedToOrder(Which(id = "shift1"), Paid.Later, Which(key = "sale-key"), 33, listOf(Entry.AddedToOrder.ToLine(1, "Deep Cleaning", sole))),
        )
    }

    @Test
    fun f024_as8_6_record_of_a_payment_names_the_sales_that_it_pays() = assertSends(
        RecordKind.Payment,
        """{"order":{"id":"o1"},"shift":{"id":"shift1"},"payment":"cash","amount_minor":44900,"sales":[{"id":"s1"},{"key":"k2"}]}""",
        Entry.OrderPaid(Which(id = "o1"), 33, Which(id = "shift1"), Paid.Cash, 44_900, listOf(Which(id = "s1"), Which(key = "k2"))),
    )

    @Test
    fun f014_record_of_steps_says_after_which_one_and_what_of_the_others() {
        val marked = Entry.OrderMarked(
            Which(key = "sale-key"),
            after = "e9",
            steps = listOf(
                Entry.OrderMarked.Mark(QueueStep.PutIn, dry, Ref("d1", "Dryer 1"), others = Others.TakenOut),
                Entry.OrderMarked.Mark(QueueStep.NotDone, dry, reason = "Customer took it wet"),
            ),
        )

        assertSends(
            RecordKind.Queue,
            """{"order":{"key":"sale-key"},"after":"e9","steps":[
                {"step":"put_in","run":{"kind":"dryer","no":1},"machine_id":"d1","others":"taken_out"},
                {"step":"not_done","run":{"kind":"dryer","no":1},"reason":"Customer took it wet"}]}""",
            marked,
        )
        assertNull(marked.request().name)
    }

    @Test
    fun f017_record_of_a_step_has_what_was_said_about_a_machine_that_ran() {
        val put = { running: Running -> Entry.OrderMarked.Mark(QueueStep.PutIn, dry, Ref("d1", "Dryer 1"), running = running) }

        assertSends(
            RecordKind.Queue,
            """{"order":{"id":"o1"},"after":null,"steps":[
                {"step":"put_in","run":{"kind":"dryer","no":1},"machine_id":"d1","running":"in_it"},
                {"step":"put_in","run":{"kind":"dryer","no":1},"machine_id":"d1","running":"stopped"}]}""",
            Entry.OrderMarked(Which(id = "o1"), after = null, listOf(put(Running.InIt), put(Running.Stopped))),
        )
    }

    /** What an app of version 5 kept is still read, and sent as it was. */
    @Test
    fun f017_record_of_a_step_made_before_the_update_is_sent_unchanged() {
        val kept = """{"type":"order_marked","order":{"id":"o1"},"after":"e9","steps":[
            {"step":"put_in","run":{"kind":"dryer","no":1},"machine":{"id":"d1","name":"Dryer 1"},"others":"together"}]}"""

        assertSends(
            RecordKind.Queue,
            """{"order":{"id":"o1"},"after":"e9","steps":[
                {"step":"put_in","run":{"kind":"dryer","no":1},"machine_id":"d1","others":"together"}]}""",
            ApiJson.decodeFromString(Entry.serializer(), kept),
        )
    }

    @Test
    fun f014_record_of_a_first_step_says_that_none_was_shown() {
        val marked = Entry.OrderMarked(Which(id = "o1"), after = null, steps = listOf(Entry.OrderMarked.Mark(QueueStep.Packed)))

        assertSends(RecordKind.Queue, """{"order":{"id":"o1"},"after":null,"steps":[{"step":"packed"}]}""", marked)
    }

    @Test
    fun f014_record_of_a_name_has_it_beside_the_data_only() {
        val named = Entry.OrderNamed(Which(id = "o1"), "Ana")

        assertSends(RecordKind.Queue, """{"order":{"id":"o1"},"steps":[{"step":"named"}]}""", named)
        assertEquals("Ana", named.request().name)
    }

    @Test
    fun f014_record_of_an_undo_names_the_step_by_its_id_or_its_record() {
        assertSends(
            RecordKind.Queue,
            """{"order":{"id":"o1"},"after":"e9","steps":[{"step":"undo","undoes":{"id":"e9"},"reason":"Wrong order"}]}""",
            Entry.StepUndone(Which(id = "o1"), after = "e9", undoes = Which(id = "e9"), reason = "Wrong order"),
        )
        assertSends(
            RecordKind.Queue,
            """{"order":{"id":"o1"},"after":null,"steps":[{"step":"undo","undoes":{"key":"k9"}}]}""",
            Entry.StepUndone(Which(id = "o1"), after = null, undoes = Which(key = "k9")),
        )
    }

    @Test
    fun f014_as8_3_a_payment_says_what_was_owed_and_how_it_was_paid() {
        assertSends(
            RecordKind.Payment,
            """{"order":{"id":"o1"},"shift":{"id":"shift1"},"payment":"cash","amount_minor":14000}""",
            Entry.OrderPaid(Which(id = "o1"), 27, Which(id = "shift1"), Paid.Cash, 14_000),
        )
        assertSends(
            RecordKind.Payment,
            """{"order":{"id":"o1"},"shift":{"id":"shift1"},"payment":"method","version_id":"v1","amount_minor":14000}""",
            Entry.OrderPaid(Which(id = "o1"), 27, Which(id = "shift1"), Paid.By(Ref("maya", "Maya"), "v1"), 14_000),
        )
    }

    @Test
    fun f014_as8_11_taking_a_payment_back_says_why() {
        assertSends(
            RecordKind.PaymentUndo,
            """{"payment":{"key":"k3"},"reason":"Wrong order"}""",
            Entry.UndoAsked(Which(key = "k3"), "Wrong order"),
        )
    }

    /** What an app of version 3 kept can still be read. */
    @Test
    fun f014_record_of_a_sale_made_before_the_update_is_still_read() {
        val kept = """{"type":"sale_made","shift":{"id":"shift1"},"paid":{"type":"cash"},"lines":[]}"""

        assertEquals(Entry.SaleMade(Which(id = "shift1"), Paid.Cash, emptyList()), ApiJson.decodeFromString(Entry.serializer(), kept))
    }

    /** What an app of version 6 kept has no parts, and is sent as it was. */
    @Test
    fun f018_as7_5_record_of_a_sale_made_before_the_update_is_sent_unchanged() {
        val kept = """{"type":"sale_made","shift":{"id":"shift1"},"paid":{"type":"cash"},"number":27,
            "lines":[{"item":{"id":"wash","name":"Wash"},"kind":"washer","quantity":2,"priceMinor":7000}]}"""

        assertSends(
            RecordKind.Sale,
            """{"shift":{"id":"shift1"},"lines":[{"item_id":"wash","quantity":2,"shown_minor":7000}],"payment":"cash","order_number":27}""",
            ApiJson.decodeFromString(Entry.serializer(), kept),
        )
    }

    @Test
    fun f018_as2_2_record_of_a_package_has_its_parts_and_keeps_their_names() {
        val parts = listOf(
            Entry.SaleMade.Part(Ref("wash", "Wash"), ItemKind.Washer, quantity = 1),
            Entry.SaleMade.Part(Ref("surf", "Surf"), ItemKind.Product, quantity = 2, choice = "Detergent"),
        )
        val sale = Entry.SaleMade(Which(id = "shift1"), Paid.Cash, listOf(Entry.SaleMade.Line(Ref("full", "Full"), ItemKind.Package, 3, 18_000, parts)), number = 27)

        assertSends(
            RecordKind.Sale,
            """{"shift":{"id":"shift1"},"lines":[{"item_id":"full","quantity":3,"shown_minor":18000,
                "parts":[{"item_id":"wash","quantity":1},{"item_id":"surf","quantity":2}]}],"payment":"cash","order_number":27}""",
            sale,
        )
        assertEquals(sale, ApiJson.decodeFromString(Entry.serializer(), ApiJson.encodeToString(Entry.serializer(), sale)))
    }

    /** What an app of version 7 kept does not say what was asked, and is sent as it was. */
    @Test
    fun f021_as3_1_record_of_a_sale_made_before_the_update_is_sent_unchanged() {
        val kept = """{"type":"sale_made","shift":{"id":"shift1"},"paid":{"type":"cash"},"number":27,"name":"Ana","lines":[
            {"item":{"id":"shoes","name":"Shoe cleaning"},"kind":"service","quantity":1,"priceMinor":25000},
            {"item":{"id":"full","name":"Full"},"kind":"package","quantity":1,"priceMinor":18000,
                "parts":[{"item":{"id":"wash","name":"Wash"},"kind":"washer","quantity":1}]}]}"""
        val entry = ApiJson.decodeFromString(Entry.serializer(), kept)

        assertSends(
            RecordKind.Sale,
            """{"shift":{"id":"shift1"},"lines":[{"item_id":"shoes","quantity":1,"shown_minor":25000},
                {"item_id":"full","quantity":1,"shown_minor":18000,"parts":[{"item_id":"wash","quantity":1}]}],"payment":"cash","order_number":27}""",
            entry,
        )
        assertEquals("Ana", entry.request().name)
    }

    @Test
    fun f021_as3_4_record_of_a_sale_says_what_each_line_or_part_asked_for() {
        val shoes = Ref("shoes", "Shoe cleaning")
        val sale = Entry.SaleMade(
            Which(id = "shift1"),
            Paid.Cash,
            listOf(
                Entry.SaleMade.Line(shoes, ItemKind.Service, 1, 25_000, tracked = true, asksPhoto = Asks.Optional, asksName = Asks.Required),
                Entry.SaleMade.Line(Ref("pair", "Fresh pair"), ItemKind.Package, 1, 30_000, listOf(Entry.SaleMade.Part(shoes, ItemKind.Service, 1, tracked = true, asksName = Asks.Optional))),
            ),
            name = "Ana",
        )

        assertSends(
            RecordKind.Sale,
            """{"shift":{"id":"shift1"},"lines":[
                {"item_id":"shoes","quantity":1,"shown_minor":25000,"asks_photo":"optional","asks_name":"required","tracked":true},
                {"item_id":"pair","quantity":1,"shown_minor":30000,"parts":[{"item_id":"shoes","quantity":1,"asks_name":"optional","tracked":true}]}],"payment":"cash"}""",
            sale,
        )
        assertEquals(sale, ApiJson.decodeFromString(Entry.serializer(), ApiJson.encodeToString(Entry.serializer(), sale)))
    }

    /** What an app of version 9 kept has no details, and is sent as it was. */
    @Test
    fun f026_as5_7_record_with_a_photo_from_before_the_update_is_sent_unchanged() {
        val by = """{"type":"method","method":{"id":"maya","name":"Maya"},"versionId":"v1","reference":{"number":"7012345678901","source":"read"},
            "photo":{"sha256":"ab12","amount_minor":14000}}"""
        val sent = """"payment":"method","version_id":"v1","reference":{"number":"7012345678901","source":"read"},"photo":{"sha256":"ab12","amount_minor":14000}"""

        assertSends(
            RecordKind.Sale,
            """{"shift":{"id":"shift1"},"lines":[],$sent}""",
            ApiJson.decodeFromString(Entry.serializer(), """{"type":"sale_made","shift":{"id":"shift1"},"paid":$by,"lines":[]}"""),
        )
        assertSends(
            RecordKind.Payment,
            """{"order":{"id":"o1"},"shift":{"id":"shift1"},$sent,"amount_minor":14000}""",
            ApiJson.decodeFromString(Entry.serializer(), """{"type":"order_paid","order":{"id":"o1"},"number":27,"shift":{"id":"shift1"},"paid":$by,"amountMinor":14000}"""),
        )
    }

    @Test
    fun f026_as5_7_record_of_a_payment_keeps_and_sends_the_details() {
        val receipt = ReceiptDetails(reference = "7AD1 40EC B92F", feeMinor = 1_500, state = ReceiptStanding.Processing)
        val by = Paid.By(Ref("maya", "Maya"), "v1", photo = PhotoNote("ab12", receipt = receipt))

        assertSends(
            RecordKind.Payment,
            """{"order":{"id":"o1"},"shift":{"id":"shift1"},"payment":"method","version_id":"v1","amount_minor":14000,
                "photo":{"sha256":"ab12","receipt":{"reference":"7AD1 40EC B92F","fee_minor":1500,"state":"processing"}}}""",
            Entry.OrderPaid(Which(id = "o1"), 27, Which(id = "shift1"), by, 14_000),
        )
    }

    private fun assertSends(kind: RecordKind, data: String, entry: Entry) {
        val request = entry.request()
        assertEquals(kind, request.kind)
        assertEquals(ApiJson.decodeFromString<JsonElement>(data), request.data)
    }

    /** As it goes out after it was kept on the tablet. */
    private fun Entry.request() =
        KeptRecord(1, 1, RecordState.Waiting, madeBy(Seller("sign-in-1", Ref("u1", "Ana")), FakeTablet())).request(MadeTime(1, certain = true))
}
