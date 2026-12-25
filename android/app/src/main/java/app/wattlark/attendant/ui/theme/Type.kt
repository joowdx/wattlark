package app.wattlark.attendant.ui.theme

import androidx.compose.material3.Typography
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import app.wattlark.attendant.R

val Inter = FontFamily(
    Font(R.font.inter_regular, FontWeight.Normal),
    Font(R.font.inter_semibold, FontWeight.SemiBold),
    Font(R.font.inter_bold, FontWeight.Bold),
)

private fun bold(size: Int, line: Int, spacing: Double) = TextStyle(
    fontFamily = Inter,
    fontWeight = FontWeight.Bold,
    fontSize = size.sp,
    lineHeight = line.sp,
    letterSpacing = spacing.em,
)

private val body = TextStyle(fontFamily = Inter, fontWeight = FontWeight.Normal, fontSize = 16.sp, lineHeight = 22.sp)
private val small = TextStyle(fontFamily = Inter, fontWeight = FontWeight.Normal, fontSize = 14.sp, lineHeight = 19.sp)
private val label = small.copy(fontWeight = FontWeight.SemiBold)

/** The names of contracts/app-ui.md "Type" on Material's slots. Nothing is under 14 sp but [PartName] and [PartFact]. */
val PhoneTypography = Typography(
    displayLarge = bold(56, 60, -0.05),
    displayMedium = bold(52, 56, -0.05),
    displaySmall = bold(34, 39, -0.035),
    headlineLarge = bold(28, 33, -0.035),
    headlineMedium = bold(28, 33, -0.035),
    headlineSmall = bold(24, 28, -0.03),
    titleLarge = bold(22, 26, -0.03),
    titleMedium = bold(17, 22, -0.01),
    titleSmall = bold(15, 20, -0.015),
    bodyLarge = body,
    bodyMedium = body,
    bodySmall = small,
    labelLarge = label,
    labelMedium = label,
    labelSmall = label,
)

/** What was in a package, under its line in a sale: smaller, so that it is not read as a line of its own (018). */
val PartName = label.copy(fontSize = 13.sp, lineHeight = 17.sp)
val PartFact = small.copy(fontSize = 12.sp, lineHeight = 16.sp)

val TabletTypography = PhoneTypography.copy(
    headlineLarge = bold(36, 42, -0.035),
    headlineMedium = bold(36, 42, -0.035),
    titleSmall = bold(17, 22, -0.015),
)
