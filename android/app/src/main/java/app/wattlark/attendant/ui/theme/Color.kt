package app.wattlark.attendant.ui.theme

import androidx.compose.ui.graphics.Color

data class AttendantPalette(
    val background: Color,
    val surface: Color,
    val surfaceHigh: Color,
    val onSurface: Color,
    val onSurfaceVariant: Color,
    val primary: Color,
    val onPrimary: Color,
    val error: Color,
    val onError: Color,
)

val DarkPalette = AttendantPalette(
    background = Color(0xFF121212),
    surface = Color(0xFF1E1E1E),
    surfaceHigh = Color(0xFF2A2A2A),
    onSurface = Color(0xFFFFFFFF),
    onSurfaceVariant = Color(0xFFB0B0B0),
    primary = Color(0xFFFFC247),
    onPrimary = Color(0xFF1A1200),
    error = Color(0xFFFF6B6B),
    onError = Color(0xFF121212),
)

val LightPalette = AttendantPalette(
    background = Color(0xFFFFFFFF),
    surface = Color(0xFFF4F4F4),
    surfaceHigh = Color(0xFFE8E8E8),
    onSurface = Color(0xFF121212),
    onSurfaceVariant = Color(0xFF5A5A5A),
    primary = Color(0xFF8A5A00),
    onPrimary = Color(0xFFFFFFFF),
    error = Color(0xFFB3261E),
    onError = Color(0xFFFFFFFF),
)

/** Kind tile colours, the same in both themes, always with [OnKindTile] text. */
object KindColors {
    val Washer = Color(0xFF1F5FAD)
    val Dryer = Color(0xFFB5462A)
    val Product = Color(0xFF6B3FA0)
    val Service = Color(0xFF1E7F6B)
    val OnKindTile = Color.White

    val all = listOf(Washer, Dryer, Product, Service)
}
