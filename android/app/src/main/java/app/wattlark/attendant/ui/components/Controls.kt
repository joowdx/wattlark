package app.wattlark.attendant.ui.components

import androidx.annotation.DrawableRes
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.indication
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.LocalTablet
import app.wattlark.attendant.ui.theme.PillShape

private const val DISABLED_ALPHA = 0.4f

/** Faint when it cannot be used now. */
fun Modifier.dimmedUnless(enabled: Boolean): Modifier = if (enabled) this else alpha(DISABLED_ALPHA)

/** One of a row of choices, drawn 36 dp high (44 on a tablet) inside its 48 dp to touch. */
@Composable
fun ChoiceChip(label: String, selected: Boolean, onSelect: () -> Unit, modifier: Modifier = Modifier) {
    val interactions = remember { MutableInteractionSource() }
    val colors = MaterialTheme.colorScheme
    Box(
        contentAlignment = Alignment.Center,
        modifier = modifier
            .defaultMinSize(48.dp, 48.dp)
            .selectable(selected, interactions, indication = null, role = Role.RadioButton, onClick = onSelect),
    ) {
        Box(
            contentAlignment = Alignment.Center,
            modifier = Modifier
                .defaultMinSize(minWidth = 44.dp, minHeight = if (LocalTablet.current) 44.dp else 36.dp)
                .clip(PillShape)
                .background(if (selected) colors.primary else AppColors.Control)
                .indication(interactions, ripple())
                .padding(horizontal = 12.dp),
        ) {
            Text(label, style = MaterialTheme.typography.labelLarge, color = if (selected) colors.onPrimary else colors.onSurface)
        }
    }
}

/** A round icon button. [drawn] is its size on screen; it is never under 48 dp to touch. */
@Composable
fun RoundButton(
    @DrawableRes icon: Int,
    spoken: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    drawn: Dp = 44.dp,
    filled: Boolean = true,
    enabled: Boolean = true,
) {
    val interactions = remember { MutableInteractionSource() }
    Box(
        contentAlignment = Alignment.Center,
        modifier = modifier
            .size(maxOf(drawn, 48.dp))
            .clickable(interactions, indication = null, enabled = enabled, role = Role.Button, onClick = onClick)
            .semantics { contentDescription = spoken },
    ) {
        Box(
            contentAlignment = Alignment.Center,
            modifier = Modifier
                .size(drawn)
                .clip(CircleShape)
                .then(if (filled) Modifier.background(AppColors.Control) else Modifier)
                .indication(interactions, ripple()),
        ) {
            Icon(painterResource(icon), contentDescription = null, modifier = Modifier.size(24.dp))
        }
    }
}

/** A pill, 48 dp high: the main action of a part of the screen. */
@Composable
fun PillButton(label: String, onClick: () -> Unit, modifier: Modifier = Modifier, enabled: Boolean = true) {
    Button(onClick = onClick, enabled = enabled, shape = PillShape, modifier = modifier.heightIn(min = 48.dp)) {
        Text(label, style = MaterialTheme.typography.titleSmall, textAlign = TextAlign.Center)
    }
}

@Composable
fun OutlinedPill(label: String, onClick: () -> Unit, modifier: Modifier = Modifier, enabled: Boolean = true) {
    OutlinedButton(
        onClick = onClick,
        enabled = enabled,
        shape = PillShape,
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline),
        colors = ButtonDefaults.outlinedButtonColors(contentColor = MaterialTheme.colorScheme.onSurface),
        modifier = modifier.heightIn(min = 48.dp),
    ) {
        Text(label, style = MaterialTheme.typography.titleSmall, textAlign = TextAlign.Center)
    }
}

/** The button that finishes a screen, 54 dp high and full width. While [busy] it shows progress. */
@Composable
fun WideButton(label: String, onClick: () -> Unit, modifier: Modifier = Modifier, enabled: Boolean = true, busy: Boolean = false) {
    Button(
        onClick = onClick,
        enabled = enabled && !busy,
        shape = PillShape,
        modifier = modifier.fillMaxWidth().heightIn(min = 54.dp),
    ) {
        if (busy) {
            BusyIndicator(modifier = Modifier.size(24.dp))
        } else {
            Text(label, style = MaterialTheme.typography.titleMedium, textAlign = TextAlign.Center)
        }
    }
}
