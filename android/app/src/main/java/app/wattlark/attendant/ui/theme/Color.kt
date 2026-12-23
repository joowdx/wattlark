package app.wattlark.attendant.ui.theme

import androidx.compose.ui.graphics.Color

/** The one dark theme (contracts/app-ui.md "Colour"). Every text pair is at least 4.5:1. */
object AppColors {
    val Background = Color(0xFF121212)
    val Sheet = Color(0xFF242424)
    val Divider = Color(0xFF3A3A3A)
    val GrabBar = Color(0xFF6A6A6A)
    val Field = Color(0xFF333333)
    val SaleFoot = Color(0xFF161616)
    val Control = Color.White.copy(alpha = 0.14f)
    val PaymentOption = Color.White.copy(alpha = 0.10f)
    val Text = Color.White
    val SecondaryText = Color(0xFFB8B8B8)
    val SecondaryOnColor = Color(0xFFE2E2E2)
    val InactiveTab = Color(0xFFB3B3B3)
    val Edge = Color(0xFF7C7C7C)
    val Warning = Color(0xFFFFC247)
    val Problem = Color(0xFFFF8080)
    val OnBanner = Color(0xFF121212)
    val Message = Color.White
    val OnMessage = Color(0xFF121212)
}

/** A picture's gradient. [dark] is also the sale bar, the sale screen and the Sell header. */
enum class PictureColors(val light: Color, val dark: Color) {
    Washer(Color(0xFF3B8BFF), Color(0xFF0B2C70)),
    Dryer(Color(0xFFFF7B42), Color(0xFF7D2013)),
    Service(Color(0xFF22C9A2), Color(0xFF07514A)),
    Product0(Color(0xFFB45CFF), Color(0xFF3E1478)),
    Product1(Color(0xFFFF5C93), Color(0xFF701240)),
    Product2(Color(0xFF7577FF), Color(0xFF23207A)),
}

/** The two large cards on Sell, left to right. */
object CardColors {
    val Washer = listOf(Color(0xFF1F66D6), Color(0xFF0B2C70))
    val Dryer = listOf(Color(0xFFC23F17), Color(0xFF6E1B10))

    val all = Washer + Dryer
}

/** What a header fades from, at [HEADER_ALPHA]. Sell with a chip uses the kind's dark colour. */
object HeaderColors {
    val Sell = Color(0xFF27479C)
    val Shift = Color(0xFF4B2A86)
    val Stock = Color(0xFF0D5A4D)
    val Closed = Color(0xFF7A1E2C)
    val Neutral = Color(0xFF333333)

    val all = listOf(Sell, Shift, Stock, Closed, Neutral)
}

const val HEADER_ALPHA = 0.75f
