@file:OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)

package dev.nativetheme.androidhost

import android.os.SystemClock
import androidx.activity.ComponentActivity
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Checkbox
import androidx.compose.material3.DrawerValue
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.ExposedDropdownMenu
import androidx.compose.material3.ExposedDropdownMenuAnchorType
import androidx.compose.material3.ExposedDropdownMenuBox
import androidx.compose.material3.ExposedDropdownMenuDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ListItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalDrawerSheet
import androidx.compose.material3.ModalNavigationDrawer
import androidx.compose.material3.NavigationDrawerItem
import androidx.compose.material3.PlainTooltip
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TextField
import androidx.compose.material3.TooltipAnchorPosition
import androidx.compose.material3.TooltipBox
import androidx.compose.material3.TooltipDefaults
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.material3.nonInteractiveScrollbar
import androidx.compose.material3.rememberDrawerState
import androidx.compose.material3.rememberTooltipState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionOnScreen
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.dp
import java.util.Collections
import java.util.concurrent.ConcurrentHashMap
import kotlin.math.roundToInt

/**
 * What MainActivity's probe mode records and what drives it, for the
 * device-clock probe passes (P-6, P-7, P-10, P-11): the events its content
 * logs in uptime milliseconds, each named part's rectangle on the screen in
 * px, the list's state, and [toggle], the one switch a test flips.
 */
object ProbeLog {
    private val events = Collections.synchronizedList(mutableListOf<String>())
    val rects = ConcurrentHashMap<String, IntArray>()

    @Volatile
    var activity: ComponentActivity? = null

    @Volatile
    var listState: LazyListState? = null

    var toggle by mutableStateOf(false)

    fun log(event: String) {
        events.add("${SystemClock.uptimeMillis()} $event")
    }

    fun drain(): List<String> = synchronized(events) { events.toList().also { events.clear() } }

    fun reset() {
        drain()
        rects.clear()
        listState = null
    }
}

/** The height of the mark at the bottom of each row of the scroll probe's list, in dp. */
const val ROW_MARK_DP = 2

/** Records the element's rectangle on the screen under [name] in [ProbeLog.rects]. */
fun Modifier.probeRect(name: String): Modifier = onGloballyPositioned { coordinates ->
    val position = coordinates.positionOnScreen()
    ProbeLog.rects[name] = intArrayOf(
        position.x.roundToInt(),
        position.y.roundToInt(),
        (position.x + coordinates.size.width).roundToInt(),
        (position.y + coordinates.size.height).roundToInt(),
    )
}

/** Logs the element's focus changes as "focus <name> <focused>". */
fun Modifier.probeFocus(name: String): Modifier = onFocusChanged { ProbeLog.log("focus $name ${it.isFocused}") }

private fun Modifier.probe(name: String): Modifier = probeRect(name).probeFocus(name)

/** The probe mode's content named [name] (the MainActivity.PROBE extra). */
@Composable
fun ProbeContent(name: String) {
    val colors = if (isSystemInDarkTheme()) darkColorScheme() else lightColorScheme()
    MaterialTheme(colorScheme = colors) {
        Surface(Modifier.fillMaxSize()) {
            Box(Modifier.windowInsetsPadding(WindowInsets.safeDrawing)) {
                when (name) {
                    "scroll" -> ScrollProbe()
                    "motion" -> MotionProbe()
                    "dialog" -> DialogProbe()
                    "window" -> WindowProbe()
                    "menu" -> MenuProbe()
                    "list" -> ListProbe()
                    "drawer" -> DrawerProbe()
                    "exposed_dropdown" -> ExposedProbe()
                    "text_field" -> TextFieldProbe()
                    "top_app_bar" -> TopAppBarProbe()
                    "tooltip" -> TooltipProbe()
                    "long_press" -> LongPressProbe()
                    else -> Text("unknown probe $name")
                }
            }
        }
    }
}

@Composable
private fun ScrollProbe() {
    val state = rememberLazyListState()
    SideEffect { ProbeLog.listState = state }
    val indicator = state.scrollIndicatorState
    LaunchedEffect(indicator) { ProbeLog.log("scroll-indicator ${indicator != null}") }
    val scrollbar = if (indicator != null) Modifier.nonInteractiveScrollbar(indicator, Orientation.Vertical) else Modifier
    // Each row's bottom 2 dp in on_surface, drawn over the row (its size unchanged): the
    // marks P-6's column strips follow through a stretch (run 51652468417's strips crossed no ink).
    val mark = MaterialTheme.colorScheme.onSurface
    LazyColumn(Modifier.fillMaxSize().then(scrollbar).probeRect("list"), state = state) {
        items(100) { index ->
            ListItem(
                modifier = Modifier.probeRect("item$index").drawWithContent {
                    drawContent()
                    val height = ROW_MARK_DP.dp.toPx()
                    drawRect(mark, topLeft = Offset(0f, size.height - height), size = Size(size.width, height))
                }
            ) { Text("Item $index") }
        }
    }
}

@Composable
private fun MotionProbe() {
    Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(16.dp)) {
        Switch(checked = ProbeLog.toggle, onCheckedChange = null, modifier = Modifier.probeRect("switch"))
        Checkbox(checked = ProbeLog.toggle, onCheckedChange = null, modifier = Modifier.probeRect("checkbox"))
        Box(Modifier.fillMaxWidth().height(48.dp).background(MaterialTheme.colorScheme.primary).probeRect("band"))
    }
}

@Composable
private fun DialogProbe() {
    Box(Modifier.fillMaxSize().probeRect("behind")) {
        Text("Behind the dialog", Modifier.padding(16.dp))
    }
    if (ProbeLog.toggle) {
        AlertDialog(
            onDismissRequest = {},
            confirmButton = { TextButton(onClick = {}) { Text("Confirm") } },
            modifier = Modifier.probeRect("dialog"),
            dismissButton = { TextButton(onClick = {}) { Text("Dismiss") } },
            title = { Text("Title") },
            text = { Text("Supporting text of the dialog.") },
        )
    }
}

@Composable
private fun WindowProbe() {
    Column(Modifier.fillMaxSize().padding(16.dp).probeRect("content"), verticalArrangement = Arrangement.spacedBy(16.dp)) {
        Text("Window probe")
        Button(onClick = {}, modifier = Modifier.probe("button")) { Text("Button") }
        Checkbox(checked = true, onCheckedChange = {}, modifier = Modifier.probe("checkbox"))
    }
}

/** The control below an open menu that a touch outside the menu lands on (K705). */
@Composable
private fun BelowButton() {
    Button(onClick = { ProbeLog.log("click below") }, modifier = Modifier.probe("below")) { Text("Below") }
}

@Composable
private fun MenuProbe() {
    var expanded by remember { mutableStateOf(false) }
    LaunchedEffect(expanded) { ProbeLog.log("expanded $expanded") }
    Column(Modifier.padding(16.dp)) {
        Box {
            Button(onClick = { ProbeLog.log("click anchor"); expanded = true }, modifier = Modifier.probe("anchor")) { Text("Menu") }
            DropdownMenu(expanded = expanded, onDismissRequest = { ProbeLog.log("dismiss-request"); expanded = false }) {
                for (index in 0 until 4) {
                    DropdownMenuItem(
                        text = { Text("Item $index") },
                        onClick = { ProbeLog.log("click item$index"); expanded = false },
                        modifier = Modifier.probe("item$index"),
                        enabled = index != 2,
                    )
                }
            }
        }
        Spacer(Modifier.height(320.dp))
        BelowButton()
    }
}

@Composable
private fun ListProbe() {
    var selected by remember { mutableIntStateOf(-1) }
    Column {
        LazyColumn(Modifier.height(480.dp).probeRect("list")) {
            items(10) { index ->
                ListItem(
                    selected = selected == index,
                    onClick = { ProbeLog.log("select row$index"); selected = index },
                    modifier = Modifier.probe("row$index"),
                    enabled = index != 4,
                ) { Text("Row $index") }
            }
        }
        BelowButton()
    }
}

@Composable
private fun DrawerProbe() {
    val state = rememberDrawerState(DrawerValue.Open)
    LaunchedEffect(state) { snapshotFlow { state.currentValue }.collect { ProbeLog.log("drawer $it") } }
    ModalNavigationDrawer(
        drawerContent = {
            ModalDrawerSheet {
                for (index in 0 until 4) {
                    NavigationDrawerItem(
                        label = { Text("Item $index") },
                        selected = index == 0,
                        onClick = { ProbeLog.log("click item$index") },
                        modifier = Modifier.probe("item$index"),
                    )
                }
            }
        },
        drawerState = state,
    ) {
        Box(Modifier.fillMaxSize().padding(16.dp)) { BelowButton() }
    }
}

@Composable
private fun ExposedProbe() {
    var expanded by remember { mutableStateOf(false) }
    var value by remember { mutableStateOf("Option 0") }
    LaunchedEffect(expanded) { ProbeLog.log("expanded $expanded") }
    Column(Modifier.padding(16.dp)) {
        ExposedDropdownMenuBox(expanded = expanded, onExpandedChange = { ProbeLog.log("expanded-change $it"); expanded = it }) {
            TextField(
                value = value,
                onValueChange = {},
                modifier = Modifier.menuAnchor(ExposedDropdownMenuAnchorType.PrimaryNotEditable).probe("field"),
                readOnly = true,
                label = { Text("Label") },
                trailingIcon = { ExposedDropdownMenuDefaults.TrailingIcon(expanded = expanded) },
            )
            ExposedDropdownMenu(expanded = expanded, onDismissRequest = { ProbeLog.log("dismiss-request"); expanded = false }) {
                for (index in 0 until 4) {
                    DropdownMenuItem(
                        text = { Text("Option $index") },
                        onClick = { ProbeLog.log("select option$index"); value = "Option $index"; expanded = false },
                        modifier = Modifier.probe("option$index"),
                    )
                }
            }
        }
        Spacer(Modifier.height(320.dp))
        BelowButton()
    }
}

@Composable
private fun TextFieldProbe() {
    var value by remember { mutableStateOf(TextFieldValue("Hello world, one text field")) }
    Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(16.dp)) {
        TextField(
            value = value,
            onValueChange = {
                ProbeLog.log("value \"${it.text}\" selection ${it.selection.start}-${it.selection.end}")
                value = it
            },
            modifier = Modifier.width(320.dp).probe("field").onPreviewKeyEvent {
                val key = it.nativeKeyEvent
                ProbeLog.log("key action ${key.action} code ${key.keyCode} repeat ${key.repeatCount} meta ${key.metaState}")
                false
            },
        )
        BelowButton()
    }
}

@Composable
private fun TopAppBarProbe() {
    Column {
        TopAppBar(
            title = { Text("Title") },
            navigationIcon = {
                IconButton(onClick = { ProbeLog.log("click navigation") }, modifier = Modifier.probe("navigation")) {
                    Icon(arrowIcon(autoMirror = true), contentDescription = "Back")
                }
            },
            actions = {
                for (index in 0 until 3) {
                    IconButton(onClick = { ProbeLog.log("click action$index") }, modifier = Modifier.probe("action$index")) {
                        Icon(DotIcon, contentDescription = "Action $index")
                    }
                }
            },
            windowInsets = WindowInsets(0, 0, 0, 0),
        )
        Box(Modifier.padding(16.dp)) { BelowButton() }
    }
}

@Composable
private fun TooltipProbe() {
    Row(Modifier.padding(top = 160.dp, start = 64.dp), horizontalArrangement = Arrangement.spacedBy(0.dp)) {
        for (index in 0 until 2) {
            val state = rememberTooltipState()
            LaunchedEffect(state) { snapshotFlow { state.isVisible }.collect { ProbeLog.log("tooltip$index visible $it") } }
            TooltipBox(
                positionProvider = TooltipDefaults.rememberTooltipPositionProvider(TooltipAnchorPosition.Above),
                tooltip = { PlainTooltip { Text("Tooltip $index") } },
                state = state,
            ) {
                IconButton(onClick = { ProbeLog.log("click anchor$index") }, modifier = Modifier.probe("anchor$index")) {
                    Icon(DotIcon, contentDescription = "Anchor $index")
                }
            }
        }
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun LongPressProbe() {
    Box(
        Modifier.padding(16.dp)
            .size(160.dp)
            .background(MaterialTheme.colorScheme.primaryContainer)
            .combinedClickable(onClick = { ProbeLog.log("click target") }, onLongClick = { ProbeLog.log("long-click target") })
            .probeRect("target")
    )
}
