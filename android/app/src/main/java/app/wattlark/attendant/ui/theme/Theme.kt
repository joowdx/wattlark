package app.wattlark.attendant.ui.theme

import androidx.compose.material3.ColorScheme
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext

/** True from 600 dp width, where the contract's tablet sizes apply. */
val LocalTablet = staticCompositionLocalOf { false }

fun Highlight.scheme(): ColorScheme = darkColorScheme(
    primary = fill,
    onPrimary = onFill,
    secondaryContainer = AppColors.Field,
    onSecondaryContainer = AppColors.Text,
    background = AppColors.Background,
    onBackground = AppColors.Text,
    surface = AppColors.Background,
    onSurface = AppColors.Text,
    surfaceVariant = AppColors.Field,
    onSurfaceVariant = AppColors.SecondaryText,
    surfaceContainerLowest = AppColors.Background,
    surfaceContainerLow = AppColors.Sheet,
    surfaceContainer = AppColors.Sheet,
    surfaceContainerHigh = AppColors.Sheet,
    surfaceContainerHighest = AppColors.Field,
    inverseSurface = AppColors.Message,
    inverseOnSurface = AppColors.OnMessage,
    inversePrimary = AppColors.OnMessage,
    outline = AppColors.Edge,
    outlineVariant = AppColors.Divider,
    error = AppColors.Problem,
    onError = AppColors.OnBanner,
)

/** Always dark, whatever the phone is set to (AS8-1). No dynamic colour, so contrast is fixed. */
@Composable
fun AttendantTheme(
    highlight: Highlight = Highlight.Green,
    motionAllowed: Boolean = true,
    content: @Composable () -> Unit,
) {
    val tablet = LocalConfiguration.current.screenWidthDp >= 600
    val assets = LocalContext.current.assets
    val pictures = remember { PictureSet.read(assets) }
    CompositionLocalProvider(
        LocalMotionAllowed provides motionAllowed,
        LocalTablet provides tablet,
        LocalPictureSet provides pictures,
        LocalContentColor provides AppColors.Text,
    ) {
        MaterialTheme(
            colorScheme = highlight.scheme(),
            typography = if (tablet) TabletTypography else PhoneTypography,
            shapes = AttendantShapes,
            content = content,
        )
    }
}
