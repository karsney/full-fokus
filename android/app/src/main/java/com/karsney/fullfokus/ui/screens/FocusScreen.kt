package com.karsney.fullfokus.ui.screens

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.DoNotDisturbOff
import androidx.compose.material.icons.outlined.GraphicEq
import androidx.compose.material.icons.outlined.Refresh
import androidx.compose.material.icons.outlined.SkipNext
import androidx.compose.material.icons.rounded.DoNotDisturbOn
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.VolumeOff
import androidx.compose.material.icons.rounded.VolumeUp
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.karsney.fullfokus.i18n.AppStrings
import com.karsney.fullfokus.model.AppState
import com.karsney.fullfokus.model.TimerMode
import com.karsney.fullfokus.model.TimerSnapshot
import com.karsney.fullfokus.model.formatDurationCompact
import com.karsney.fullfokus.model.formatMmSs
import com.karsney.fullfokus.model.todayKey
import com.karsney.fullfokus.ui.theme.subjectColor
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun FocusScreen(
    state: AppState,
    timer: TimerSnapshot,
    strings: AppStrings,
    onToggleRun: () -> Unit,
    onSetMode: (TimerMode) -> Unit,
    onReset: () -> Unit,
    onSkip: () -> Unit,
    onFinishFlow: () -> Unit,
    onSelectTask: (Long) -> Unit,
    onQuickAddTask: (String) -> Unit,
    onUpdateAudio: (Float, Float, Float, Boolean) -> Unit,
    onToggleDnd: () -> Boolean,
    hasDndAccess: () -> Boolean,
    onOpenDndSettings: () -> Unit
) {
    val cs = MaterialTheme.colorScheme
    val isDark = state.settings.theme.isDark
    val haptic = LocalHapticFeedback.current

    var showResetConfirm by remember { mutableStateOf(false) }
    var showSoundSheet by remember { mutableStateOf(false) }
    var showSubjectSheet by remember { mutableStateOf(false) }
    var showDndDialog by remember { mutableStateOf(false) }
    var quickTaskText by remember { mutableStateOf("") }

    val activeTask = state.tasks.firstOrNull { it.id == state.activeTaskId }
    val today = todayKey()
    val todaySessions = state.sessions.filter { it.date == today }
    val todayMinutes = todaySessions.sumOf { it.minutes }

    val progress = when {
        timer.inOverrun -> 1f
        timer.totalSecs <= 0L -> 0f
        else -> (1f - timer.remainingSecs.toFloat() / timer.totalSecs.toFloat()).coerceIn(0f, 1f)
    }

    val ringColor = if (timer.inOverrun) {
        cs.primary
    } else if (activeTask != null && timer.mode == TimerMode.FOCUS) {
        subjectColor(activeTask.colorIdx, isDark)
    } else {
        cs.primary
    }

    val timeLabel = if (timer.inOverrun) {
        "+${formatMmSs(timer.overrunSecs)}"
    } else {
        formatMmSs(timer.remainingSecs)
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 20.dp, vertical = 16.dp),
        horizontalAlignment = Alignment.CenterHorizontally
    ) {
        SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth()) {
            val modes = listOf(
                TimerMode.FOCUS to strings.modeFocus,
                TimerMode.SHORT_BREAK to strings.modeShort,
                TimerMode.LONG_BREAK to strings.modeLong
            )
            modes.forEachIndexed { idx, (mode, label) ->
                SegmentedButton(
                    selected = timer.mode == mode,
                    onClick = { onSetMode(mode) },
                    shape = SegmentedButtonDefaults.itemShape(index = idx, count = modes.size),
                    label = { Text(label, maxLines = 1, overflow = TextOverflow.Ellipsis) }
                )
            }
        }

        Spacer(modifier = Modifier.height(24.dp))

        Surface(
            onClick = { showSubjectSheet = true },
            shape = RoundedCornerShape(24.dp),
            color = cs.surfaceContainerHigh
        ) {
            Row(
                modifier = Modifier.padding(horizontal = 16.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                if (activeTask != null) {
                    Box(
                        modifier = Modifier
                            .size(9.dp)
                            .clip(CircleShape)
                            .background(subjectColor(activeTask.colorIdx, isDark))
                    )
                }
                Text(
                    text = activeTask?.title ?: strings.noSubject,
                    style = MaterialTheme.typography.labelLarge,
                    color = cs.onSurface,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }
        }

        Spacer(modifier = Modifier.weight(1f))

        Box(
            modifier = Modifier.size(268.dp),
            contentAlignment = Alignment.Center
        ) {
            Canvas(modifier = Modifier.fillMaxSize()) {
                val strokeWidth = 10.dp.toPx()
                val inset = strokeWidth + 6.dp.toPx()
                val arcSize = Size(size.width - inset * 2f, size.height - inset * 2f)
                val topLeft = Offset(inset, inset)
                val center = Offset(size.width / 2f, size.height / 2f)
                val tickOuter = size.minDimension / 2f - strokeWidth - 14.dp.toPx()

                drawArc(
                    color = cs.surfaceContainerHigh,
                    startAngle = -90f,
                    sweepAngle = 360f,
                    useCenter = false,
                    topLeft = topLeft,
                    size = arcSize,
                    style = Stroke(width = strokeWidth, cap = StrokeCap.Round)
                )

                val tickCount = 60
                for (i in 0 until tickCount) {
                    val angleRad = (i * 6.0 - 90.0) * PI / 180.0
                    val isMajor = i % 5 == 0
                    val inner = tickOuter - (if (isMajor) 8.dp.toPx() else 4.dp.toPx())
                    drawLine(
                        color = cs.onSurfaceVariant.copy(alpha = if (isMajor) 0.45f else 0.18f),
                        start = Offset(
                            center.x + (cos(angleRad) * inner).toFloat(),
                            center.y + (sin(angleRad) * inner).toFloat()
                        ),
                        end = Offset(
                            center.x + (cos(angleRad) * tickOuter).toFloat(),
                            center.y + (sin(angleRad) * tickOuter).toFloat()
                        ),
                        strokeWidth = if (isMajor) 2.dp.toPx() else 1.2.dp.toPx(),
                        cap = StrokeCap.Round
                    )
                }

                if (progress > 0f) {
                    drawArc(
                        color = ringColor,
                        startAngle = -90f,
                        sweepAngle = 360f * progress,
                        useCenter = false,
                        topLeft = topLeft,
                        size = arcSize,
                        style = Stroke(width = strokeWidth, cap = StrokeCap.Round)
                    )
                }
            }

            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Text(
                    text = timeLabel,
                    style = TextStyle(
                        fontSize = 54.sp,
                        fontWeight = FontWeight.Light,
                        fontFeatureSettings = "tnum"
                    ),
                    color = if (timer.inOverrun) cs.primary else cs.onBackground
                )
                Spacer(modifier = Modifier.height(6.dp))
                val subtitle = if (timer.inOverrun) {
                    strings.flowRunning
                } else {
                    val interval = state.settings.longBreakInterval.coerceAtLeast(1)
                    val step = (todaySessions.size % interval) + 1
                    "$step / $interval"
                }
                Text(
                    text = subtitle,
                    style = MaterialTheme.typography.bodyMedium,
                    color = if (timer.inOverrun) cs.primary else cs.onSurfaceVariant
                )
            }
        }

        Spacer(modifier = Modifier.weight(1f))

        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            FilledTonalIconButton(
                onClick = {
                    if (timer.sessionElapsedSecs > 5L || timer.isRunning || timer.inOverrun) {
                        showResetConfirm = true
                    } else {
                        onReset()
                    }
                },
                modifier = Modifier.size(52.dp)
            ) {
                Icon(Icons.Outlined.Refresh, contentDescription = strings.reset)
            }

            Button(
                onClick = {
                    haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                    if (timer.inOverrun) onFinishFlow() else onToggleRun()
                },
                modifier = Modifier
                    .height(56.dp)
                    .width(164.dp),
                shape = RoundedCornerShape(28.dp),
                colors = ButtonDefaults.buttonColors(
                    containerColor = if (timer.inOverrun) cs.primary else cs.secondary,
                    contentColor = if (timer.inOverrun) cs.onPrimary else cs.onSecondary
                )
            ) {
                Icon(
                    imageVector = if (timer.isRunning && !timer.inOverrun) {
                        Icons.Rounded.Pause
                    } else {
                        Icons.Rounded.PlayArrow
                    },
                    contentDescription = null
                )
                Spacer(modifier = Modifier.width(6.dp))
                Text(
                    text = when {
                        timer.inOverrun -> strings.takeBreak
                        timer.isRunning -> strings.pause
                        else -> strings.start
                    },
                    style = MaterialTheme.typography.titleMedium,
                    maxLines = 1
                )
            }

            FilledTonalIconButton(
                onClick = {
                    haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                    onSkip()
                },
                modifier = Modifier.size(52.dp)
            ) {
                Icon(Icons.Outlined.SkipNext, contentDescription = strings.skip)
            }
        }

        Spacer(modifier = Modifier.height(24.dp))

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            val hasSound = !state.settings.soundMuted &&
                (state.settings.rainVol > 0.01f || state.settings.brownVol > 0.01f || state.settings.roomVol > 0.01f)
            FilledTonalButton(
                onClick = { showSoundSheet = true },
                modifier = Modifier.weight(1f),
                colors = ButtonDefaults.filledTonalButtonColors(
                    containerColor = if (hasSound) cs.primaryContainer else cs.surfaceContainerHigh,
                    contentColor = if (hasSound) cs.onPrimaryContainer else cs.onSurface
                )
            ) {
                Icon(Icons.Outlined.GraphicEq, contentDescription = null, modifier = Modifier.size(18.dp))
                Spacer(modifier = Modifier.width(6.dp))
                Text(strings.sound, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }

            FilledTonalButton(
                onClick = {
                    if (!hasDndAccess()) {
                        showDndDialog = true
                    } else {
                        onToggleDnd()
                    }
                },
                modifier = Modifier.weight(1f),
                colors = ButtonDefaults.filledTonalButtonColors(
                    containerColor = if (timer.dndActive) cs.primaryContainer else cs.surfaceContainerHigh,
                    contentColor = if (timer.dndActive) cs.onPrimaryContainer else cs.onSurface
                )
            ) {
                Icon(
                    imageVector = if (timer.dndActive) Icons.Rounded.DoNotDisturbOn else Icons.Outlined.DoNotDisturbOff,
                    contentDescription = null,
                    modifier = Modifier.size(18.dp)
                )
                Spacer(modifier = Modifier.width(6.dp))
                Text(
                    text = if (timer.dndActive) strings.dndOn else strings.dnd,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }
        }

        Spacer(modifier = Modifier.height(12.dp))

        Text(
            text = "${strings.todayPrefix}: ${todaySessions.size} ${strings.sessionsWord}, ${
                formatDurationCompact(todayMinutes, strings.hoursShort, strings.minUnit)
            }",
            style = MaterialTheme.typography.bodySmall,
            color = cs.onSurfaceVariant
        )
    }

    if (showResetConfirm) {
        AlertDialog(
            onDismissRequest = { showResetConfirm = false },
            title = { Text(strings.resetTitle) },
            text = { Text(strings.resetBody) },
            confirmButton = {
                Button(onClick = {
                    showResetConfirm = false
                    onReset()
                }) {
                    Text(strings.confirm)
                }
            },
            dismissButton = {
                TextButton(onClick = { showResetConfirm = false }) {
                    Text(strings.cancel)
                }
            }
        )
    }

    if (showDndDialog) {
        AlertDialog(
            onDismissRequest = { showDndDialog = false },
            title = { Text(strings.dndPermissionTitle) },
            text = { Text(strings.dndPermissionBody) },
            confirmButton = {
                Button(onClick = {
                    showDndDialog = false
                    onOpenDndSettings()
                }) {
                    Text(strings.dndGrantAction)
                }
            },
            dismissButton = {
                TextButton(onClick = { showDndDialog = false }) {
                    Text(strings.cancel)
                }
            }
        )
    }

    if (showSoundSheet) {
        ModalBottomSheet(onDismissRequest = { showSoundSheet = false }) {
            val st = state.settings
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 24.dp)
                    .padding(bottom = 32.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(strings.sound, style = MaterialTheme.typography.titleLarge)
                    FilledTonalButton(
                        onClick = { onUpdateAudio(st.rainVol, st.brownVol, st.roomVol, !st.soundMuted) }
                    ) {
                        Icon(
                            if (st.soundMuted) Icons.Rounded.VolumeOff else Icons.Rounded.VolumeUp,
                            contentDescription = null,
                            modifier = Modifier.size(18.dp)
                        )
                        Spacer(modifier = Modifier.width(6.dp))
                        Text(if (st.soundMuted) strings.unmute else strings.mute)
                    }
                }

                AmbientSliderRow(strings.rain, st.rainVol) {
                    onUpdateAudio(it, st.brownVol, st.roomVol, false)
                }
                AmbientSliderRow(strings.brownNoise, st.brownVol) {
                    onUpdateAudio(st.rainVol, it, st.roomVol, false)
                }
                AmbientSliderRow(strings.roomAmbience, st.roomVol) {
                    onUpdateAudio(st.rainVol, st.brownVol, it, false)
                }
            }
        }
    }

    if (showSubjectSheet) {
        ModalBottomSheet(onDismissRequest = { showSubjectSheet = false }) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 24.dp)
                    .padding(bottom = 32.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                Text(strings.noSubject, style = MaterialTheme.typography.titleLarge)
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    OutlinedTextField(
                        value = quickTaskText,
                        onValueChange = { quickTaskText = it },
                        placeholder = { Text(strings.taskPlaceholder) },
                        singleLine = true,
                        modifier = Modifier.weight(1f)
                    )
                    Button(
                        onClick = {
                            if (quickTaskText.isNotBlank()) {
                                onQuickAddTask(quickTaskText)
                                quickTaskText = ""
                                showSubjectSheet = false
                            }
                        }
                    ) {
                        Text(strings.add)
                    }
                }

                state.tasks.filterNot { it.done }.forEach { task ->
                    Surface(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(14.dp))
                            .clickable {
                                onSelectTask(task.id)
                                showSubjectSheet = false
                            },
                        color = if (task.id == state.activeTaskId) {
                            cs.primaryContainer
                        } else {
                            cs.surfaceContainerHigh
                        }
                    ) {
                        Row(
                            modifier = Modifier.padding(horizontal = 16.dp, vertical = 12.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(10.dp)
                        ) {
                            Box(
                                modifier = Modifier
                                    .size(10.dp)
                                    .clip(CircleShape)
                                    .background(subjectColor(task.colorIdx, isDark))
                            )
                            Text(
                                text = task.title,
                                style = MaterialTheme.typography.bodyLarge,
                                modifier = Modifier.weight(1f),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                            Text(
                                text = formatDurationCompact(task.focusedMinutes, strings.hoursShort, strings.minUnit),
                                style = MaterialTheme.typography.bodySmall,
                                color = cs.onSurfaceVariant
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun AmbientSliderRow(
    label: String,
    value: Float,
    onChange: (Float) -> Unit
) {
    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Text(label, style = MaterialTheme.typography.bodyMedium)
            Text(
                "${(value * 100).toInt()}%",
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
        }
        Slider(value = value, onValueChange = onChange)
    }
}
