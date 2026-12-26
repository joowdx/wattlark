package app.wattlark.attendant.sale

/** A shop whose services use products: Ariel, which is sold too, and Shoe Cleaner, which is not. */
object UsesShop {
    const val CATALOGUE = """{"items":[
        {"id":"wash","name":"Wash","kind":"washer","price_minor":7000,"asks_name":"optional","uses":[{"item_id":"ariel","amount":1}]},
        {"id":"clean","name":"Shoe Cleaning","kind":"service","price_minor":15000,"uses":[{"item_id":"cleaner","amount":30}],
            "add_ons":["whiten"]},
        {"id":"whiten","name":"Whitening","kind":"service","price_minor":5000,"sold":"add_on","uses":[{"item_id":"cleaner","amount":20}]},
        {"id":"full","name":"Full","kind":"package","price_minor":18000,"parts":[
            {"quantity":2,"name":null,"items":["wash"],"usual":"wash"},{"quantity":1,"name":"Detergent","items":["ariel"],"usual":"ariel"}],
            "left_out":[{"part":"wash","item_id":"ariel"}]},
        {"id":"ariel","name":"Ariel","kind":"product","price_minor":1200,"unit":"sachet","on_hand":1,"low":false,"below_zero":false},
        {"id":"cleaner","name":"Shoe Cleaner","kind":"product","sold":"not_sold","price_minor":null,"unit":"ml","on_hand":5500,"low":false,
            "below_zero":false,"pack":{"name":"jug","units":4000}}
    ],"machines":[]}"""

    val NO_ARIEL = CATALOGUE.replace("\"on_hand\":1,", "\"on_hand\":0,")
    val LITTLE_CLEANER = CATALOGUE.replace("\"on_hand\":5500", "\"on_hand\":40")
}
