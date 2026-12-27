package app.wattlark.attendant.sale

import app.wattlark.attendant.photos.ServicePhoto
import app.wattlark.attendant.ui.sale.SaleViewModel

/** A price list of a shop that cleans shoes, with add-ons for its services and for a package. */
object AddOnShop {
    private const val DEEP_OFFERS = """"add_ons":["sole","laces","water","rush"]"""
    private const val SOLE = """"kind":"service","price_minor":15000,"sold":"add_on","one_only":true"""
    private const val SHOE_CARE = """"items":["fold","press"],"usual":"fold""""
    const val CATALOGUE = """{"items":[
        {"id":"deep","name":"Deep Cleaning","kind":"service","price_minor":29900,"sold":"alone",$DEEP_OFFERS},
        {"id":"care","name":"Shoe care","kind":"package","price_minor":40000,"add_ons":["sole","water"],"parts":[{"quantity":2,"name":null,"items":["shine"],"usual":"shine"},{"quantity":1,"name":"Finish",$SHOE_CARE}]},
        {"id":"wash","name":"Wash","kind":"washer","price_minor":7000},
        {"id":"sole","name":"Sole Unyellowing",$SOLE},
        {"id":"laces","name":"New laces","kind":"product","price_minor":8000,"unit":"pair","on_hand":3,"low":false,"below_zero":false,"sold":"add_on"},
        {"id":"water","name":"Water Repellent","kind":"service","price_minor":9900,"sold":"add_on","asks_photo":"required"},
        {"id":"rush","name":"Rush Service","kind":"service","price_minor":5000,"sold":"add_on","asks_name":"required","tracked":true},
        {"id":"shine","name":"Shine","kind":"service","price_minor":10000,"sold":"choice","asks_photo":"optional"},
        {"id":"fold","name":"Fold","kind":"service","price_minor":10000,"sold":"choice","asks_photo":"required","asks_name":"required","tracked":true},
        {"id":"press","name":"Press","kind":"service","price_minor":10000,"sold":"choice"},
        {"id":"conditioner","name":"Conditioner","kind":"product","price_minor":1000,"unit":"sachet","on_hand":5,"low":false,"below_zero":false,"sold":"choice"}
    ],"machines":[]}"""

    /** Sole Unyellowing costs more, Deep Cleaning is without the repellent, and one pair of laces is the most. */
    val CHANGED = CATALOGUE
        .replace(SOLE, SOLE.replace("15000", "16000"))
        .replace(DEEP_OFFERS, """"add_ons":["sole","laces","rush"]""")
        .replace(""""below_zero":false,"sold":"add_on"""", """"below_zero":false,"sold":"add_on","one_only":true""")
    val NO_LACES = CATALOGUE.replace("\"on_hand\":3", "\"on_hand\":0")
}

/** Opens the add-ons of the only line at [piece], or at all with null. */
fun SaleViewModel.openAddOns(piece: Int? = 1) {
    addOns.open(PhotoPlace(state.value.lines.single().id))
    addOns.lookAt(piece)
}

fun SaleViewModel.photograph(piece: Int = 1, part: Int? = null) {
    photos.open(PhotoPlace(state.value.lines.single().id, part, piece))
    photos.taken(byteArrayOf(piece.toByte(), (part ?: -1).toByte()))
    photos.goOn()
}

/** The add-ons of each single item of the only line, by id. */
val SaleViewModel.takenByEach: List<Map<String, Long>>
    get() = state.value.lines.single().rows.map { one -> one.addOns.associate { it.item.id to it.quantity } }

val SaleViewModel.photosOfEach: List<List<ServicePhoto>> get() = state.value.lines.single().rows.map { it.photos.taken }
