@file:OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)

package dev.nativetheme.androidhost

import androidx.compose.foundation.background
import androidx.compose.foundation.interaction.FocusInteraction
import androidx.compose.foundation.interaction.HoverInteraction
import androidx.compose.foundation.interaction.Interaction
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.PressInteraction
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.ElevatedButton
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Badge
import androidx.compose.material3.Card
import androidx.compose.material3.Checkbox
import androidx.compose.material3.DatePicker
import androidx.compose.material3.DrawerValue
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.ExposedDropdownMenu
import androidx.compose.material3.ExposedDropdownMenuAnchorType
import androidx.compose.material3.ExposedDropdownMenuBox
import androidx.compose.material3.ExposedDropdownMenuDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.InputChip
import androidx.compose.material3.InputChipDefaults
import androidx.compose.material3.ListItem
import androidx.compose.material3.MenuDefaults
import androidx.compose.material3.ModalDrawerSheet
import androidx.compose.material3.ModalNavigationDrawer
import androidx.compose.material3.NavigationDrawerItem
import androidx.compose.material3.OutlinedCard
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.PlainTooltip
import androidx.compose.material3.PrimaryTabRow
import androidx.compose.material3.RadioButton
import androidx.compose.material3.RichTooltip
import androidx.compose.material3.ScrollableTabRow
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SelectableDropdownMenuItem
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Slider
import androidx.compose.material3.Snackbar
import androidx.compose.material3.Switch
import androidx.compose.material3.Tab
import androidx.compose.material3.TextField
import androidx.compose.material3.TooltipAnchorPosition
import androidx.compose.material3.TooltipBox
import androidx.compose.material3.TooltipDefaults
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.VerticalDragHandle
import androidx.compose.material3.rememberDatePickerState
import androidx.compose.material3.rememberDrawerState
import androidx.compose.material3.rememberSliderState
import androidx.compose.material3.rememberTooltipState
import androidx.compose.ui.Alignment
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.path
import androidx.compose.ui.unit.Dp
import java.time.LocalDate
import java.time.ZoneOffset

/** The baseline colour schemes; dynamic colour is never used. */
enum class Scheme(val colors: () -> ColorScheme) {
    Light({ lightColorScheme() }),
    Dark({ darkColorScheme() }),
}

enum class Style(val label: String) {
    Filled("Filled"),
    Tonal("Tonal"),
    Outlined("Outlined"),
    Text("Text"),
    Elevated("Elevated"),
}

/**
 * A button state. The interactive states are the interaction a real input
 * would emit into the button's [MutableInteractionSource]; [press] is the
 * pointer's position, the button's centre.
 */
enum class ButtonState(val enabled: Boolean) {
    Normal(true),
    Pressed(true),
    Hovered(true),
    Focused(true),
    Disabled(false);

    fun interaction(press: Offset): Interaction? = when (this) {
        Pressed -> PressInteraction.Press(press)
        Hovered -> HoverInteraction.Enter()
        Focused -> FocusInteraction.Focus()
        Normal, Disabled -> null
    }
}

const val SPECIMEN_TAG = "specimen"
const val BUTTON_TAG = "button"

/** The margin around the button, wide enough for its shadow. */
val SpecimenMargin = 16.dp

/** One button on the scheme's surface colour, with [SpecimenMargin] around it. */
@Composable
fun Specimen(
    scheme: Scheme,
    style: Style,
    state: ButtonState,
    interactionSource: MutableInteractionSource,
) {
    MaterialTheme(colorScheme = scheme.colors()) {
        Box(
            Modifier.testTag(SPECIMEN_TAG)
                .background(MaterialTheme.colorScheme.surface)
                .padding(SpecimenMargin)
        ) {
            val modifier = Modifier.testTag(BUTTON_TAG)
            val onClick = {}
            val label: @Composable () -> Unit = { Text(style.label) }
            when (style) {
                Style.Filled -> Button(onClick, modifier, state.enabled, interactionSource = interactionSource) { label() }
                Style.Tonal -> FilledTonalButton(onClick, modifier, state.enabled, interactionSource = interactionSource) { label() }
                Style.Outlined -> OutlinedButton(onClick, modifier, state.enabled, interactionSource = interactionSource) { label() }
                Style.Text -> TextButton(onClick, modifier, state.enabled, interactionSource = interactionSource) { label() }
                Style.Elevated -> ElevatedButton(onClick, modifier, state.enabled, interactionSource = interactionSource) { label() }
            }
        }
    }
}

/**
 * A state of a [SheetSpecimen]: [Hovered] and [Pressed] are made by input
 * on the specimen's [PART_TARGET] part, [Disabled] and [Selected] by the
 * composable's own parameters.
 */
enum class SheetState { Rest, Hovered, Pressed, Disabled, Selected }

/** The test tag of a sheet specimen's root, the box its PNG is captured from. */
const val SHEET_TAG = "sheet"

/** Test tags of the parts a probe reads start with this. */
const val PART_PREFIX = "part:"

/** The part hovered and pressed, and the control a probe focuses or drives. */
const val PART_TARGET = "part:target"

private val Interactive = listOf(SheetState.Rest, SheetState.Hovered, SheetState.Pressed, SheetState.Disabled)
private val Selectable = Interactive + SheetState.Selected
private val RestOnly = listOf(SheetState.Rest)

/**
 * The specimen sheet of the 0.8.5 probe passes (P-4 and the settings loop):
 * one Material 3 component each, at its defaults except for its content.
 * [margin] is the room around it in its PNG, [fill] a specimen that takes
 * the whole window (a drawer, a date picker).
 */
enum class SheetSpecimen(
    val id: String,
    val states: List<SheetState>,
    val margin: Dp = SpecimenMargin,
    val fill: Boolean = false,
) {
    ListOneLine("list.one_line", Selectable),
    ListTwoLine("list.two_line", Selectable),
    ListThreeLine("list.three_line", Selectable),
    ListStatic("list.one_line_static", RestOnly),
    Menu("menu.dropdown", Interactive),
    ExposedClosed("exposed_dropdown.closed", Interactive),
    ExposedOpen("exposed_dropdown.open", RestOnly),
    TabsPrimary("tabs.primary", Interactive),
    TabsScrollable("tabs.scrollable", Interactive),
    TopAppBar("top_app_bar", Interactive),
    ChipInput("chip.input", Selectable),
    ChipInputAvatar("chip.input_avatar_trailing", Selectable),
    Badges("badge", RestOnly),
    DatePicker("date_picker", RestOnly, margin = 0.dp),
    Dialog("dialog.alert", RestOnly),
    Segmented("segmented_button", Interactive),
    TextFieldOutlined("text_field.outlined", Interactive),
    TextFieldFilled("text_field.filled", Interactive),
    Slider("slider", Interactive),
    CheckboxRow("checkbox", Selectable),
    RadioRow("radio_button", Selectable),
    SwitchRow("switch", Selectable),
    Drawer("navigation_drawer", listOf(SheetState.Rest, SheetState.Hovered, SheetState.Pressed), margin = 0.dp, fill = true),
    CardOutlined("card.outlined", RestOnly),
    CardFilled("card.filled", RestOnly),
    Snackbar("snackbar", RestOnly),
    TooltipPlain("tooltip.plain", RestOnly),
    TooltipRich("tooltip.rich", RestOnly),
    DragHandle("drag_handle", listOf(SheetState.Rest, SheetState.Hovered, SheetState.Pressed)),
    Divider("divider", RestOnly),
    ButtonFilled("button.filled", Interactive),
    Arrows("icons.arrows", RestOnly),
}

/** A 24 dp arrow pointing to the start side; [autoMirror] as an app sets it on an icon that has a direction. */
fun arrowIcon(autoMirror: Boolean): ImageVector =
    ImageVector.Builder(
        name = if (autoMirror) "ArrowAutoMirrored" else "ArrowFixed",
        defaultWidth = 24.dp,
        defaultHeight = 24.dp,
        viewportWidth = 24f,
        viewportHeight = 24f,
        autoMirror = autoMirror,
    ).path(fill = SolidColor(Color.Black)) {
        moveTo(4f, 12f)
        lineTo(12f, 4f)
        lineTo(12f, 9f)
        lineTo(20f, 9f)
        lineTo(20f, 15f)
        lineTo(12f, 15f)
        lineTo(12f, 20f)
        close()
    }.build()

/** A 24 dp filled circle of 16 dp, the specimens' generic icon. */
val DotIcon: ImageVector =
    ImageVector.Builder(
        name = "Dot",
        defaultWidth = 24.dp,
        defaultHeight = 24.dp,
        viewportWidth = 24f,
        viewportHeight = 24f,
    ).path(fill = SolidColor(Color.Black)) {
        moveTo(4f, 12f)
        arcTo(8f, 8f, 0f, isMoreThanHalf = true, isPositiveArc = true, x1 = 20f, y1 = 12f)
        arcTo(8f, 8f, 0f, isMoreThanHalf = true, isPositiveArc = true, x1 = 4f, y1 = 12f)
        close()
    }.build()

/** The date the date picker shows selected, 2026-01-15 (UTC): a fixed month, so that today's mark never shows. */
val SheetDateMillis: Long = LocalDate.of(2026, 1, 15).atStartOfDay(ZoneOffset.UTC).toInstant().toEpochMilli()

private fun Modifier.part(name: String): Modifier = testTag(PART_PREFIX + name)

private fun Modifier.target(): Modifier = testTag(PART_TARGET)

@Composable
private fun DotPart(name: String, modifier: Modifier = Modifier) {
    Icon(DotIcon, contentDescription = null, modifier = modifier.part(name))
}

/**
 * One [SheetSpecimen] in [colors], on the scheme's surface, with its margin
 * around it, in the root tagged [SHEET_TAG]. [enabled] and [selected] come
 * from the state drawn.
 */
@Composable
fun SheetRoot(specimen: SheetSpecimen, colors: ColorScheme, enabled: Boolean, selected: Boolean) {
    MaterialTheme(colorScheme = colors) {
        val root = if (specimen.fill) Modifier.fillMaxSize() else Modifier
        Box(
            root.testTag(SHEET_TAG)
                .background(MaterialTheme.colorScheme.surface)
                .padding(specimen.margin)
        ) {
            SheetContent(specimen, enabled, selected)
        }
    }
}

@Composable
private fun SheetContent(specimen: SheetSpecimen, enabled: Boolean, selected: Boolean) {
    when (specimen) {
        SheetSpecimen.ListOneLine, SheetSpecimen.ListTwoLine, SheetSpecimen.ListThreeLine -> {
            val leading: @Composable () -> Unit = { DotPart("leading") }
            val trailing: @Composable () -> Unit = { Text("100+", Modifier.part("trailing")) }
            val overline: (@Composable () -> Unit)? =
                if (specimen == SheetSpecimen.ListThreeLine) ({ Text("Overline", Modifier.part("overline")) }) else null
            val supporting: (@Composable () -> Unit)? =
                if (specimen == SheetSpecimen.ListOneLine) null else ({ Text("Supporting text", Modifier.part("supporting")) })
            val headline: @Composable () -> Unit = { Text("Headline", Modifier.part("headline")) }
            Box(Modifier.width(320.dp)) {
                if (selected) {
                    ListItem(
                        selected = true,
                        onClick = {},
                        modifier = Modifier.target(),
                        enabled = enabled,
                        leadingContent = leading,
                        trailingContent = trailing,
                        overlineContent = overline,
                        supportingContent = supporting,
                        content = headline,
                    )
                } else {
                    ListItem(
                        onClick = {},
                        modifier = Modifier.target(),
                        enabled = enabled,
                        leadingContent = leading,
                        trailingContent = trailing,
                        overlineContent = overline,
                        supportingContent = supporting,
                        content = headline,
                    )
                }
            }
        }
        SheetSpecimen.ListStatic -> Box(Modifier.width(320.dp)) {
            ListItem(
                modifier = Modifier.part("row"),
                leadingContent = { DotPart("leading") },
                trailingContent = { Text("100+", Modifier.part("trailing")) },
            ) { Text("Headline", Modifier.part("headline")) }
        }
        SheetSpecimen.Menu -> Box {
            Button(onClick = {}, modifier = Modifier.part("anchor")) { Text("Menu") }
            DropdownMenu(expanded = true, onDismissRequest = {}) {
                DropdownMenuItem(
                    text = { Text("Cut", Modifier.part("popup.item0.text")) },
                    onClick = {},
                    modifier = Modifier.target(),
                    leadingIcon = { DotPart("popup.item0.leading") },
                    trailingIcon = { Text("Ctrl+X", Modifier.part("popup.item0.trailing")) },
                    enabled = enabled,
                )
                DropdownMenuItem(
                    text = { Text("Copy", Modifier.part("popup.item1.text")) },
                    onClick = {},
                    modifier = Modifier.part("popup.item1"),
                    enabled = enabled,
                )
                HorizontalDivider(Modifier.part("popup.divider"))
                SelectableDropdownMenuItem(
                    selected = true,
                    onClick = {},
                    text = { Text("Selected", Modifier.part("popup.item2.text")) },
                    shapes = MenuDefaults.itemShapes(),
                    modifier = Modifier.part("popup.item2"),
                    enabled = enabled,
                )
            }
        }
        SheetSpecimen.ExposedClosed, SheetSpecimen.ExposedOpen -> {
            val expanded = specimen == SheetSpecimen.ExposedOpen
            Box(Modifier.width(280.dp)) {
                ExposedDropdownMenuBox(expanded = expanded, onExpandedChange = {}) {
                    TextField(
                        value = "Option 1",
                        onValueChange = {},
                        modifier = Modifier.menuAnchor(ExposedDropdownMenuAnchorType.PrimaryNotEditable).target(),
                        enabled = enabled,
                        readOnly = true,
                        label = { Text("Label", Modifier.part("label")) },
                        trailingIcon = { ExposedDropdownMenuDefaults.TrailingIcon(expanded = expanded, modifier = Modifier.part("trailing")) },
                    )
                    ExposedDropdownMenu(expanded = expanded, onDismissRequest = {}) {
                        for (index in 1..3) {
                            DropdownMenuItem(
                                text = { Text("Option $index", Modifier.part("popup.item$index.text")) },
                                onClick = {},
                                modifier = Modifier.part("popup.item$index"),
                            )
                        }
                    }
                }
            }
        }
        SheetSpecimen.TabsPrimary -> Box(Modifier.width(320.dp)) {
            PrimaryTabRow(selectedTabIndex = 0) { SheetTabs(enabled) }
        }
        SheetSpecimen.TabsScrollable -> Box(Modifier.width(320.dp)) {
            @Suppress("DEPRECATION")
            ScrollableTabRow(selectedTabIndex = 0) { SheetTabs(enabled) }
        }
        SheetSpecimen.TopAppBar -> Box(Modifier.width(320.dp)) {
            TopAppBar(
                title = { Text("Title", Modifier.part("title")) },
                navigationIcon = {
                    IconButton(onClick = {}, modifier = Modifier.target(), enabled = enabled) {
                        Icon(arrowIcon(autoMirror = true), contentDescription = "Back", modifier = Modifier.part("navigation_icon"))
                    }
                },
                actions = {
                    for (index in 0 until 3) {
                        IconButton(onClick = {}, modifier = Modifier.part("action$index"), enabled = enabled) {
                            Icon(DotIcon, contentDescription = "Action $index")
                        }
                    }
                },
                windowInsets = WindowInsets(0, 0, 0, 0),
            )
        }
        SheetSpecimen.ChipInput -> InputChip(
            selected = selected,
            onClick = {},
            label = { Text("Input", Modifier.part("label")) },
            modifier = Modifier.target(),
            enabled = enabled,
        )
        SheetSpecimen.ChipInputAvatar -> InputChip(
            selected = selected,
            onClick = {},
            label = { Text("Input", Modifier.part("label")) },
            modifier = Modifier.target(),
            enabled = enabled,
            avatar = { Icon(DotIcon, contentDescription = null, modifier = Modifier.size(InputChipDefaults.AvatarSize).part("avatar")) },
            trailingIcon = { Icon(DotIcon, contentDescription = null, modifier = Modifier.size(InputChipDefaults.IconSize).part("trailing")) },
        )
        SheetSpecimen.Badges -> Row(horizontalArrangement = Arrangement.spacedBy(16.dp), verticalAlignment = Alignment.CenterVertically) {
            Badge(Modifier.part("small"))
            Badge(Modifier.part("one_digit")) { Text("8") }
            Badge(Modifier.part("max")) { Text("999+") }
        }
        SheetSpecimen.DatePicker -> DatePicker(
            state = rememberDatePickerState(initialSelectedDateMillis = SheetDateMillis),
            modifier = Modifier.part("picker"),
        )
        SheetSpecimen.Dialog -> {
            Box(Modifier.size(48.dp).part("behind"))
            AlertDialog(
                onDismissRequest = {},
                confirmButton = { TextButton(onClick = {}, modifier = Modifier.part("popup.confirm")) { Text("Confirm") } },
                modifier = Modifier.part("popup.dialog"),
                dismissButton = { TextButton(onClick = {}, modifier = Modifier.part("popup.dismiss")) { Text("Dismiss") } },
                icon = { DotPart("popup.icon") },
                title = { Text("Title", Modifier.part("popup.title")) },
                text = { Text("Supporting text of the dialog.", Modifier.part("popup.text")) },
            )
        }
        SheetSpecimen.Segmented -> SingleChoiceSegmentedButtonRow(Modifier.part("row")) {
            for (index in 0 until 3) {
                SegmentedButton(
                    selected = index == 0,
                    onClick = {},
                    shape = SegmentedButtonDefaults.itemShape(index = index, count = 3),
                    modifier = if (index == 1) Modifier.target() else Modifier.part("segment$index"),
                    enabled = enabled,
                ) { Text("Item $index", Modifier.part("segment$index.label")) }
            }
        }
        SheetSpecimen.TextFieldOutlined -> OutlinedTextField(
            value = "Text",
            onValueChange = {},
            modifier = Modifier.width(280.dp).target(),
            enabled = enabled,
            label = { Text("Label", Modifier.part("label")) },
            leadingIcon = { DotPart("leading") },
            trailingIcon = { DotPart("trailing") },
            supportingText = { Text("Supporting text", Modifier.part("supporting")) },
        )
        SheetSpecimen.TextFieldFilled -> TextField(
            value = "Text",
            onValueChange = {},
            modifier = Modifier.width(280.dp).target(),
            enabled = enabled,
            label = { Text("Label", Modifier.part("label")) },
            leadingIcon = { DotPart("leading") },
            trailingIcon = { DotPart("trailing") },
            supportingText = { Text("Supporting text", Modifier.part("supporting")) },
        )
        SheetSpecimen.Slider -> Box(Modifier.width(280.dp)) {
            Slider(
                state = rememberSliderState(value = 0.4f, steps = 4),
                onValueChange = {},
                modifier = Modifier.target(),
                enabled = enabled,
            )
        }
        SheetSpecimen.CheckboxRow -> Row(verticalAlignment = Alignment.CenterVertically) {
            Checkbox(checked = selected, onCheckedChange = {}, modifier = Modifier.target(), enabled = enabled)
            Text("Checkbox", Modifier.part("label"))
        }
        SheetSpecimen.RadioRow -> Row(verticalAlignment = Alignment.CenterVertically) {
            RadioButton(selected = selected, onClick = {}, modifier = Modifier.target(), enabled = enabled)
            Text("Radio button", Modifier.part("label"))
        }
        SheetSpecimen.SwitchRow -> Row(verticalAlignment = Alignment.CenterVertically) {
            Switch(checked = selected, onCheckedChange = {}, modifier = Modifier.target(), enabled = enabled)
            Text("Switch", Modifier.padding(start = 16.dp).part("label"))
        }
        SheetSpecimen.Drawer -> ModalNavigationDrawer(
            drawerContent = {
                ModalDrawerSheet(Modifier.part("sheet")) {
                    for (index in 0 until 3) {
                        NavigationDrawerItem(
                            label = { Text("Item $index", Modifier.part("item$index.label")) },
                            selected = index == 0,
                            onClick = {},
                            modifier = if (index == 1) Modifier.target() else Modifier.part("item$index"),
                            icon = { DotPart("item$index.icon") },
                        )
                    }
                }
            },
            drawerState = rememberDrawerState(DrawerValue.Open),
        ) { Box(Modifier.fillMaxSize().part("content")) }
        SheetSpecimen.CardOutlined -> OutlinedCard(Modifier.part("card")) {
            Box(Modifier.size(160.dp, 80.dp).padding(16.dp)) { Text("Outlined", Modifier.part("text")) }
        }
        SheetSpecimen.CardFilled -> Card(Modifier.part("card")) {
            Box(Modifier.size(160.dp, 80.dp).padding(16.dp)) { Text("Filled", Modifier.part("text")) }
        }
        SheetSpecimen.Snackbar -> Box(Modifier.width(320.dp)) {
            Snackbar(
                modifier = Modifier.part("snackbar"),
                action = { TextButton(onClick = {}, modifier = Modifier.part("action")) { Text("Action") } },
            ) { Text("Message", Modifier.part("text")) }
        }
        SheetSpecimen.TooltipPlain, SheetSpecimen.TooltipRich -> Box(Modifier.padding(top = 96.dp, start = 96.dp, end = 96.dp)) {
            TooltipBox(
                positionProvider = TooltipDefaults.rememberTooltipPositionProvider(TooltipAnchorPosition.Above),
                tooltip = {
                    if (specimen == SheetSpecimen.TooltipPlain) {
                        PlainTooltip(Modifier.part("popup.tooltip")) { Text("Plain tooltip", Modifier.part("popup.text")) }
                    } else {
                        RichTooltip(
                            modifier = Modifier.part("popup.tooltip"),
                            title = { Text("Title", Modifier.part("popup.title")) },
                            action = { TextButton(onClick = {}, modifier = Modifier.part("popup.action")) { Text("Action") } },
                        ) { Text("Rich tooltip text", Modifier.part("popup.text")) }
                    }
                },
                state = rememberTooltipState(initialIsVisible = true, isPersistent = true),
            ) {
                IconButton(onClick = {}, modifier = Modifier.part("anchor")) { Icon(DotIcon, contentDescription = "Anchor") }
            }
        }
        SheetSpecimen.DragHandle -> VerticalDragHandle(Modifier.target())
        SheetSpecimen.Divider -> Box(Modifier.width(200.dp)) { HorizontalDivider(Modifier.part("hairline")) }
        SheetSpecimen.ButtonFilled -> Button(onClick = {}, modifier = Modifier.target(), enabled = enabled) {
            Text("Button", Modifier.part("label"))
        }
        SheetSpecimen.Arrows -> Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
            Icon(arrowIcon(autoMirror = true), contentDescription = null, modifier = Modifier.part("arrow_auto_mirrored"))
            Icon(arrowIcon(autoMirror = false), contentDescription = null, modifier = Modifier.part("arrow_fixed"))
        }
    }
}

@Composable
private fun SheetTabs(enabled: Boolean) {
    for (index in 0 until 3) {
        Tab(
            selected = index == 0,
            onClick = {},
            modifier = if (index == 1) Modifier.target() else Modifier.part("tab$index"),
            enabled = enabled,
            text = { Text("Tab $index", Modifier.part("tab$index.label")) },
        )
    }
}
