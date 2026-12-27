package app.wattlark.attendant.sale

import app.wattlark.attendant.ui.sale.SaleViewModel

/** A price list with a product in three sizes, and a service with a type and a colour that offers add-ons. */
object VariantShop {
    private const val SPRAY = """"kind":"product","unit":"bottle","low":false,"below_zero":false,"family":"spray""""
    private const val SHOES = """"kind":"service","add_ons":[{"id":"sole","not_for":[]},{"id":"water","not_for":[]}],"family":"shoes""""
    private val PREMIUM = SHOES.replace("""water","not_for":[]""", """water","not_for":["premium"]""")
    private const val SPRAY_FAMILY = """{"id":"spray","name":"Linen Spray","options":[
        {"id":"size","name":"Size","values":[{"id":"s100","name":"100 ml"},{"id":"s200","name":"200 ml"},{"id":"s500","name":"500 ml"}]}]},"""
    private const val SPRAY_100 = """{"id":"spray100","name":"Linen Spray, 100 ml","price_minor":12000,"on_hand":10,$SPRAY,"values":["s100"]},"""
    private const val SPRAY_200 = """{"id":"spray200","name":"Linen Spray, 200 ml","price_minor":20000,"on_hand":3,$SPRAY,"values":["s200"]},"""
    private const val SPRAY_500 = """{"id":"spray500","name":"Linen Spray, 500 ml","price_minor":35000,"on_hand":0,$SPRAY,"values":["s500"]},"""

    val CATALOGUE = """{"families":[$SPRAY_FAMILY
        {"id":"shoes","name":"Shoe Cleaning","options":[
            {"id":"type","name":"Type","values":[{"id":"basic","name":"Basic"},{"id":"deep","name":"Deep"},{"id":"premium","name":"Premium"}]},
            {"id":"colour","name":"Colour","values":[{"id":"white","name":"White"},{"id":"colored","name":"Colored"}]}]},
        {"id":"softener","name":"Softener","options":[{"id":"scent","name":"Scent","values":[{"id":"blue","name":"Blue"},{"id":"pink","name":"Pink"}]}]},
        {"id":"laces","name":"Laces","options":[{"id":"shade","name":"Shade","values":[{"id":"black","name":"Black"}]}]}
    ],"items":[
        {"id":"iron","name":"Ironing","kind":"service","price_minor":5000},
        $SPRAY_100$SPRAY_200$SPRAY_500
        {"id":"basicwhite","name":"Shoe Cleaning, Basic, White","price_minor":19900,$SHOES,"values":["basic","white"]},
        {"id":"basiccolored","name":"Shoe Cleaning, Basic, Colored","price_minor":19900,$SHOES,"values":["basic","colored"]},
        {"id":"deepwhite","name":"Shoe Cleaning, Deep, White","price_minor":29900,$SHOES,"values":["deep","white"]},
        {"id":"deepcolored","name":"Shoe Cleaning, Deep, Colored","price_minor":34900,$SHOES,"values":["deep","colored"]},
        {"id":"premiumwhite","name":"Shoe Cleaning, Premium, White","price_minor":49900,$PREMIUM,"values":["premium","white"]},
        {"id":"blue","name":"Softener, Blue","kind":"product","price_minor":1000,"unit":"sachet","on_hand":5,"sold":"choice","family":"softener","values":["blue"]},
        {"id":"pink","name":"Softener, Pink","kind":"product","price_minor":1200,"unit":"sachet","on_hand":4,"sold":"choice","family":"softener","values":["pink"]},
        {"id":"black","name":"Laces, Black","kind":"service","price_minor":8000,"sold":"add_on","family":"laces","values":["black"]},
        {"id":"full","name":"Full","kind":"package","price_minor":18000,"parts":[
            {"quantity":1,"name":null,"items":["iron"],"usual":"iron"},{"quantity":1,"name":"Fabcon","items":["blue","pink"],"usual":"blue"}]},
        {"id":"sole","name":"Sole Unyellowing","kind":"service","price_minor":15000,"sold":"add_on","one_only":true},
        {"id":"water","name":"Water Repellent","kind":"service","price_minor":9900,"sold":"add_on"}
    ],"machines":[]}"""

    /** Shoe Cleaning takes a photo when the attendant wants one. */
    val WITH_PHOTOS = CATALOGUE.replace(""""family":"shoes"""", """"family":"shoes","asks_photo":"optional"""")

    /** Of the 200 ml. */
    val DEARER = CATALOGUE.replace("\"price_minor\":20000", "\"price_minor\":22000")
    val WITHOUT_200 = CATALOGUE.replace(SPRAY_200, "")

    /** Before it had variants: the 100 ml is the row of then. */
    val PLAIN = CATALOGUE.replace(SPRAY_FAMILY, "").replace(SPRAY_200 + SPRAY_500, "")
        .replace("Linen Spray, 100 ml", "Linen Spray").replace(""","family":"spray","values":["s100"]""", "")

    /** As [PLAIN], with a row that was dropped when it got variants. */
    val PLAIN_THEN_DROPPED = PLAIN.replace("spray100", "sprayrow")
}

/** Picks the values with these ids on the open sheet, one after the other. */
fun SaleViewModel.pickValues(vararg ids: String) = ids.forEach { id ->
    val at = state.value.catalogue!!.families.first { it.id == state.value.variantsOpen?.familyId }.options.indexOfFirst { option -> option.values.any { it.id == id } }
    variants.pick(at, id)
}

fun SaleViewModel.add(familyId: String, vararg ids: String) {
    variants.open(familyId)
    pickValues(*ids)
}

val SaleViewModel.sold: List<Pair<String, Long>> get() = state.value.lines.map { it.item.name to it.quantity }
