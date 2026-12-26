package app.wattlark.attendant.ui.sale

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.components.RoundButton
import app.wattlark.attendant.ui.theme.AppColors

/** Finds an item by its name; × empties it, to go on typing. */
@Composable
internal fun SearchField(typed: String, onTyped: (String) -> Unit) {
    val interactions = remember { MutableInteractionSource() }
    val focused by interactions.collectIsFocusedAsState()
    val focus = remember { FocusRequester() }
    val keyboard = LocalSoftwareKeyboardController.current
    val colors = MaterialTheme.colorScheme
    val shape = MaterialTheme.shapes.small
    val style = MaterialTheme.typography.bodyLarge
    val spoken = stringResource(R.string.search_items)
    Row(
        verticalAlignment = Alignment.CenterVertically,
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 52.dp)
            .background(AppColors.Control, shape)
            .then(if (focused) Modifier.border(2.dp, colors.primary, shape) else Modifier),
    ) {
        Icon(
            painterResource(R.drawable.ic_search),
            contentDescription = null,
            tint = AppColors.SecondaryOnColor,
            modifier = Modifier.padding(horizontal = 13.dp).size(24.dp),
        )
        BasicTextField(
            value = typed,
            onValueChange = onTyped,
            singleLine = true,
            textStyle = style.copy(color = colors.onSurface),
            cursorBrush = SolidColor(colors.primary),
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
            keyboardActions = KeyboardActions { keyboard?.hide() },
            interactionSource = interactions,
            modifier = Modifier.weight(1f).focusRequester(focus).semantics { contentDescription = spoken },
            decorationBox = { field ->
                Box(contentAlignment = Alignment.CenterStart, modifier = Modifier.heightIn(min = 52.dp)) {
                    if (typed.isEmpty()) {
                        Text(stringResource(R.string.search), style = style, color = AppColors.SecondaryOnColor, modifier = Modifier.clearAndSetSemantics {})
                    }
                    field()
                }
            },
        )
        if (typed.isNotEmpty()) {
            RoundButton(
                R.drawable.ic_close,
                stringResource(R.string.search_clear),
                onClick = {
                    onTyped("")
                    focus.requestFocus()
                },
                filled = false,
            )
        }
    }
}
