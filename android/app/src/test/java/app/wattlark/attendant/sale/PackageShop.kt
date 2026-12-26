package app.wattlark.attendant.sale

import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.ui.sale.SaleScreenState
import app.wattlark.attendant.ui.sale.SaleViewModel
import kotlinx.coroutines.flow.first

/** A price list with two packages: Standard, and Full with two choices. */
object PackageShop {
    private const val WASH_AND_DRY = """{"quantity":1,"name":null,"items":["wash"],"usual":"wash"},{"quantity":1,"name":null,"items":["dry"],"usual":"dry"}"""
    private const val CHOICES = """{"quantity":1,"name":"Detergent","items":["ariel","surf","tide"],"usual":"ariel"},
        {"quantity":1,"name":"Fabcon","items":["del","downy"],"usual":"downy"}"""
    private const val PACKAGES = """
        {"id":"full","name":"Full","kind":"package","price_minor":18000,"parts":[$WASH_AND_DRY,$CHOICES]},
        {"id":"standard","name":"Standard","kind":"package","price_minor":13000,"parts":[$WASH_AND_DRY]},"""
    const val CATALOGUE = """{"items":[$PACKAGES
        {"id":"wash","name":"Wash","kind":"washer","price_minor":7000,"asks_name":"optional"},
        {"id":"dry","name":"Dry","kind":"dryer","price_minor":7000,"asks_name":"optional"},
        {"id":"fold","name":"Folding","kind":"service","price_minor":3000},
        {"id":"ariel","name":"Ariel","kind":"product","price_minor":1200,"unit":"sachet","on_hand":9,"low":false,"below_zero":false},
        {"id":"del","name":"Del","kind":"product","price_minor":1000,"unit":"sachet","on_hand":2,"low":false,"below_zero":false},
        {"id":"downy","name":"Downy","kind":"product","price_minor":1000,"unit":"sachet","on_hand":4,"low":false,"below_zero":false},
        {"id":"surf","name":"Surf","kind":"product","price_minor":1100,"unit":"sachet","on_hand":5,"low":false,"below_zero":false},
        {"id":"tide","name":"Tide","kind":"product","price_minor":1300,"unit":"sachet","on_hand":0,"low":true,"below_zero":false}
    ],"machines":[]}"""
    val WITHOUT_PACKAGES = CATALOGUE.replace(PACKAGES, "")

    /** Full costs more, has folding instead of the dry, and two washes. */
    val CHANGED = CATALOGUE.replace(
        "18000,\"parts\":[$WASH_AND_DRY",
        """19000,"parts":[{"quantity":2,"name":null,"items":["wash"],"usual":"wash"},{"quantity":1,"name":null,"items":["fold"],"usual":"fold"}""",
    )

    /** Folding and a sachet in the packages, in place of the wash and the dry. */
    val WITHOUT_MACHINES = CATALOGUE.replace(WASH_AND_DRY, """{"quantity":1,"items":["fold"],"usual":"fold"},{"quantity":1,"items":["ariel"],"usual":"ariel"}""")

    /** The package of [WITHOUT_MACHINES] with a folding that needs a photo and a name and is followed in the queue. */
    val FOLDING_ASKS = WITHOUT_MACHINES.replace("\"service\",\"price_minor\":3000", "\"service\",\"price_minor\":3000,\"asks_photo\":\"required\",\"asks_name\":\"required\",\"tracked\":true")

    /** With Tide on the shelf. */
    val WITH_TIDE = CATALOGUE.replace("\"on_hand\":0,\"low\":true", "\"on_hand\":3,\"low\":false")

    /** Ariel, the usual detergent, ran out. */
    val NO_ARIEL = CATALOGUE.replace("\"on_hand\":9", "\"on_hand\":0")

    /** Full with two detergents, one of them Surf as usual. */
    val TWO_DETERGENTS = WITH_TIDE.replace("\"Fabcon\",\"items\":[\"del\",\"downy\"],\"usual\":\"downy\"", "\"Detergent\",\"items\":[\"ariel\",\"surf\"],\"usual\":\"surf\"")

    /** Full's detergent is called soap. */
    val RENAMED = CATALOGUE.replace("\"Detergent\"", "\"Soap\"")

    /** Surf is no longer one of Full's detergents. */
    val WITHOUT_SURF = CATALOGUE.replace(""""ariel","surf","tide"""", """"ariel","tide"""")
}

/** An open shift with this price list on screen and nothing in the sale. */
suspend fun TestShop.selling(catalogue: String = PackageShop.CATALOGUE): SaleViewModel {
    hasOpenShift()
    hasNumbers(27, 28)
    server.enqueue(apiResponse(200, catalogue))
    val sale = SaleViewModel(container)
    sale.state.first { state -> state.catalogue?.items?.all { state.canAdd(it) } == true }
    return sale
}

suspend fun TestShop.pricesAre(catalogue: String) =
    container.cache.keep(Answer.Prices, ApiResult.Ok(ApiJson.decodeFromString<Catalogue>(catalogue), through = 0))

fun SaleScreenState.item(id: String): CatalogueItem = catalogue!!.items.first { it.id == id }

fun SaleViewModel.tap(id: String) = tap(state.value.item(id))

fun SaleViewModel.pick(line: DraftLine, choice: String, itemId: String) = pick(line, line.parts.indexOfFirst { it.choice == choice }, itemId)

/** What one of the line has, as the attendant reads it. */
val DraftLine.contents: List<String?> get() = parts.map { it.item?.name }
