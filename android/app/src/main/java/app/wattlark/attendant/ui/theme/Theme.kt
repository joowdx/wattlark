package app.wattlark.attendant.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable

private fun AttendantPalette.toDarkScheme() = darkColorScheme(
    primary = primary,
    onPrimary = onPrimary,
    background = background,
    onBackground = onSurface,
    surface = surface,
    onSurface = onSurface,
    surfaceVariant = surfaceHigh,
    onSurfaceVariant = onSurfaceVariant,
    surfaceContainerLowest = background,
    surfaceContainerLow = surface,
    surfaceContainer = surface,
    surfaceContainerHigh = surfaceHigh,
    surfaceContainerHighest = surfaceHigh,
    error = error,
    onError = onError,
)

private fun AttendantPalette.toLightScheme() = lightColorScheme(
    primary = primary,
    onPrimary = onPrimary,
    background = background,
    onBackground = onSurface,
    surface = surface,
    onSurface = onSurface,
    surfaceVariant = surfaceHigh,
    onSurfaceVariant = onSurfaceVariant,
    surfaceContainerLowest = background,
    surfaceContainerLow = surface,
    surfaceContainer = surface,
    surfaceContainerHigh = surfaceHigh,
    surfaceContainerHighest = surfaceHigh,
    error = error,
    onError = onError,
)

private val DarkScheme: ColorScheme = DarkPalette.toDarkScheme()
private val LightScheme: ColorScheme = LightPalette.toLightScheme()

/** Dark by default; light only when the system is light. No dynamic colour, so contrast is fixed. */
@Composable
fun AttendantTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    content: @Composable () -> Unit,
) {
    MaterialTheme(
        colorScheme = if (darkTheme) DarkScheme else LightScheme,
        typography = AttendantTypography,
        shapes = AttendantShapes,
        content = content,
    )
}
