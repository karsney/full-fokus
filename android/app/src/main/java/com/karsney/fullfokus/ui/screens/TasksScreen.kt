package com.karsney.fullfokus.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.AddTask
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.PushPin
import androidx.compose.material.icons.rounded.PushPin
import androidx.compose.material3.Button
import androidx.compose.material3.Checkbox
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.karsney.fullfokus.i18n.AppStrings
import com.karsney.fullfokus.model.AppState
import com.karsney.fullfokus.model.TaskFilter
import com.karsney.fullfokus.model.TasksTab
import com.karsney.fullfokus.model.formatDurationCompact
import com.karsney.fullfokus.ui.components.FullFokusConfirmDialog
import com.karsney.fullfokus.ui.theme.SUBJECT_COUNT
import com.karsney.fullfokus.ui.theme.subjectColor
import java.time.LocalDate
import java.time.temporal.ChronoUnit

@Composable
fun TasksScreen(
    state: AppState,
    strings: AppStrings,
    onSelectTask: (Long) -> Unit,
    onAddTask: (String, Int, Int) -> Unit,
    onToggleTaskDone: (Long) -> Unit,
    onDeleteTask: (Long) -> Unit,
    onClearDone: () -> Unit,
    onAddGoal: (String, String, Int, Int) -> Unit,
    onDeleteGoal: (Long) -> Unit,
    onAddNote: (String) -> Unit,
    onToggleNotePin: (Long) -> Unit,
    onDeleteNote: (Long) -> Unit,
    onConvertNoteToTask: (Long) -> Unit
) {
    val cs = MaterialTheme.colorScheme
    val isDark = state.settings.theme.isDark

    var tab by remember { mutableStateOf(TasksTab.TASKS) }
    var filter by remember { mutableStateOf(TaskFilter.ALL) }
    var taskInput by remember { mutableStateOf("") }
    var selectedColor by remember { mutableIntStateOf(0) }
    var targetSessions by remember { mutableIntStateOf(2) }

    var goalTitle by remember { mutableStateOf("") }
    var goalDate by remember { mutableStateOf(LocalDate.now().plusDays(14).toString()) }
    var goalHours by remember { mutableStateOf("10") }

    var noteInput by remember { mutableStateOf("") }
    var pendingDeleteTaskId by remember { mutableStateOf<Long?>(null) }
    var pendingDeleteGoalId by remember { mutableStateOf<Long?>(null) }
    var pendingDeleteNoteId by remember { mutableStateOf<Long?>(null) }
    var showClearDoneConfirm by remember { mutableStateOf(false) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .imePadding()
            .padding(horizontal = 20.dp, vertical = 16.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp)
    ) {
        SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth()) {
            val tabs = listOf(
                TasksTab.TASKS to strings.tabTasks,
                TasksTab.GOALS to strings.tabGoals,
                TasksTab.NOTES to "${strings.tabNotes} (${state.notes.size})"
            )
            tabs.forEachIndexed { idx, (t, label) ->
                SegmentedButton(
                    selected = tab == t,
                    onClick = { tab = t },
                    shape = SegmentedButtonDefaults.itemShape(index = idx, count = tabs.size),
                    label = { Text(label, maxLines = 1, overflow = TextOverflow.Ellipsis) }
                )
            }
        }

        when (tab) {
            TasksTab.TASKS -> {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    OutlinedTextField(
                        value = taskInput,
                        onValueChange = { taskInput = it },
                        placeholder = { Text(strings.taskPlaceholder) },
                        singleLine = true,
                        modifier = Modifier.weight(1f)
                    )
                    Button(
                        onClick = {
                            if (taskInput.isNotBlank()) {
                                onAddTask(taskInput, selectedColor, targetSessions)
                                taskInput = ""
                            }
                        }
                    ) {
                        Text(strings.add)
                    }
                }

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        for (c in 0 until SUBJECT_COUNT) {
                            val color = subjectColor(c, isDark)
                            val active = c == selectedColor
                            Box(
                                modifier = Modifier
                                    .size(22.dp)
                                    .clip(CircleShape)
                                    .background(color)
                                    .then(
                                        if (active) Modifier.border(2.dp, cs.onBackground, CircleShape)
                                        else Modifier
                                    )
                                    .clickable { selectedColor = c }
                            )
                        }
                    }

                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(4.dp)
                    ) {
                        Text(strings.target, style = MaterialTheme.typography.bodySmall, color = cs.onSurfaceVariant)
                        TextButton(onClick = { if (targetSessions > 1) targetSessions -= 1 }) { Text("-") }
                        Text("$targetSessions", style = MaterialTheme.typography.bodyMedium)
                        TextButton(onClick = { if (targetSessions < 16) targetSessions += 1 }) { Text("+") }
                    }
                }

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        listOf(
                            TaskFilter.ALL to strings.filterAll,
                            TaskFilter.ACTIVE to strings.filterActive,
                            TaskFilter.DONE to strings.filterDone
                        ).forEach { (f, label) ->
                            FilterChip(
                                selected = filter == f,
                                onClick = { filter = f },
                                label = { Text(label) }
                            )
                        }
                    }
                    if (state.tasks.any { it.done }) {
                        TextButton(onClick = { showClearDoneConfirm = true }) {
                            Text(strings.clearDone)
                        }
                    }
                }

                val shown = state.tasks.filter {
                    when (filter) {
                        TaskFilter.ALL -> true
                        TaskFilter.ACTIVE -> !it.done
                        TaskFilter.DONE -> it.done
                    }
                }

                if (shown.isEmpty()) {
                    EmptyPlaceholder(strings.noTasks)
                } else {
                    LazyColumn(
                        verticalArrangement = Arrangement.spacedBy(10.dp),
                        modifier = Modifier.fillMaxSize()
                    ) {
                        items(shown, key = { it.id }) { task ->
                            val isActive = task.id == state.activeTaskId
                            val accent = subjectColor(task.colorIdx, isDark)
                            val prog = (task.completedSessions.toFloat() / task.targetSessions.coerceAtLeast(1)).coerceIn(0f, 1f)
                            Surface(
                                shape = RoundedCornerShape(16.dp),
                                color = if (isActive) cs.primaryContainer else cs.surfaceContainer,
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clickable { onSelectTask(task.id) }
                            ) {
                                Row(
                                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 10.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                                ) {
                                    Checkbox(
                                        checked = task.done,
                                        onCheckedChange = { onToggleTaskDone(task.id) }
                                    )
                                    Column(modifier = Modifier.weight(1f)) {
                                        Row(
                                            verticalAlignment = Alignment.CenterVertically,
                                            horizontalArrangement = Arrangement.spacedBy(6.dp)
                                        ) {
                                            Box(
                                                modifier = Modifier
                                                    .size(8.dp)
                                                    .clip(CircleShape)
                                                    .background(accent)
                                            )
                                            Text(
                                                text = task.title,
                                                style = MaterialTheme.typography.bodyLarge,
                                                textDecoration = if (task.done) TextDecoration.LineThrough else TextDecoration.None,
                                                maxLines = 1,
                                                overflow = TextOverflow.Ellipsis
                                            )
                                        }
                                        Spacer(modifier = Modifier.height(4.dp))
                                        Text(
                                            text = "${task.completedSessions}/${task.targetSessions}  ${
                                                formatDurationCompact(task.focusedMinutes, strings.hoursShort, strings.minUnit)
                                            }",
                                            style = MaterialTheme.typography.bodySmall,
                                            color = cs.onSurfaceVariant
                                        )
                                        Spacer(modifier = Modifier.height(6.dp))
                                        LinearProgressIndicator(
                                            progress = { prog },
                                            color = accent,
                                            trackColor = cs.surfaceContainerHighest,
                                            modifier = Modifier
                                                .fillMaxWidth()
                                                .height(4.dp)
                                                .clip(RoundedCornerShape(4.dp))
                                        )
                                    }
                                    IconButton(onClick = { pendingDeleteTaskId = task.id }) {
                                        Icon(Icons.Outlined.Close, contentDescription = null)
                                    }
                                }
                            }
                        }
                    }
                }
            }

            TasksTab.GOALS -> {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedTextField(
                        value = goalTitle,
                        onValueChange = { goalTitle = it },
                        placeholder = { Text(strings.goalTitleHint) },
                        singleLine = true,
                        modifier = Modifier.fillMaxWidth()
                    )
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        OutlinedTextField(
                            value = goalDate,
                            onValueChange = { goalDate = it },
                            placeholder = { Text(strings.goalDateHint) },
                            singleLine = true,
                            modifier = Modifier.weight(1.3f)
                        )
                        OutlinedTextField(
                            value = goalHours,
                            onValueChange = { goalHours = it.filter(Char::isDigit) },
                            placeholder = { Text(strings.goalHoursHint) },
                            singleLine = true,
                            modifier = Modifier.weight(0.7f)
                        )
                        Button(
                            onClick = {
                                val hrs = goalHours.toIntOrNull() ?: 10
                                if (goalTitle.isNotBlank() && goalDate.isNotBlank()) {
                                    onAddGoal(goalTitle, goalDate, hrs, selectedColor)
                                    goalTitle = ""
                                }
                            }
                        ) {
                            Text(strings.add)
                        }
                    }
                }

                if (state.goals.isEmpty()) {
                    EmptyPlaceholder(strings.noGoals)
                } else {
                    LazyColumn(
                        verticalArrangement = Arrangement.spacedBy(10.dp),
                        modifier = Modifier.fillMaxSize()
                    ) {
                        items(state.goals, key = { it.id }) { goal ->
                            val needle = goal.title.trim().lowercase()
                            val focusedMins = state.sessions
                                .filter {
                                    val hay = it.subject.lowercase()
                                    needle.isNotEmpty() && (hay.contains(needle) || needle.contains(hay))
                                }
                                .sumOf { it.minutes }
                            val targetMins = (goal.targetHours * 60).coerceAtLeast(1)
                            val prog = (focusedMins.toFloat() / targetMins).coerceIn(0f, 1f)
                            val accent = subjectColor(goal.colorIdx, isDark)
                            val dayText = runCatching {
                                val d = LocalDate.parse(goal.date)
                                val diff = ChronoUnit.DAYS.between(LocalDate.now(), d)
                                when {
                                    diff > 0L -> "$diff ${strings.daysLeft}"
                                    diff == 0L -> strings.goalDueToday
                                    else -> strings.goalPassed
                                }
                            }.getOrDefault(goal.date)

                            Surface(
                                shape = RoundedCornerShape(16.dp),
                                color = cs.surfaceContainer,
                                modifier = Modifier.fillMaxWidth()
                            ) {
                                Row(
                                    modifier = Modifier.padding(16.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(10.dp)
                                ) {
                                    Column(modifier = Modifier.weight(1f)) {
                                        Text(goal.title, style = MaterialTheme.typography.titleMedium)
                                        Spacer(modifier = Modifier.height(2.dp))
                                        Text(
                                            "$dayText  ${formatDurationCompact(focusedMins, strings.hoursShort, strings.minUnit)} / ${goal.targetHours} ${strings.hoursShort}",
                                            style = MaterialTheme.typography.bodySmall,
                                            color = cs.onSurfaceVariant
                                        )
                                        Spacer(modifier = Modifier.height(8.dp))
                                        LinearProgressIndicator(
                                            progress = { prog },
                                            color = accent,
                                            trackColor = cs.surfaceContainerHighest,
                                            modifier = Modifier
                                                .fillMaxWidth()
                                                .height(6.dp)
                                                .clip(RoundedCornerShape(6.dp))
                                        )
                                    }
                                    IconButton(onClick = { pendingDeleteGoalId = goal.id }) {
                                        Icon(Icons.Outlined.Close, contentDescription = null)
                                    }
                                }
                            }
                        }
                    }
                }
            }

            TasksTab.NOTES -> {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    OutlinedTextField(
                        value = noteInput,
                        onValueChange = { noteInput = it },
                        placeholder = { Text(strings.noteHint) },
                        singleLine = true,
                        modifier = Modifier.weight(1f)
                    )
                    Button(
                        onClick = {
                            if (noteInput.isNotBlank()) {
                                onAddNote(noteInput)
                                noteInput = ""
                            }
                        }
                    ) {
                        Text(strings.add)
                    }
                }

                if (state.notes.isEmpty()) {
                    EmptyPlaceholder(strings.noNotes)
                } else {
                    LazyColumn(
                        verticalArrangement = Arrangement.spacedBy(10.dp),
                        modifier = Modifier.fillMaxSize()
                    ) {
                        items(state.notes, key = { it.id }) { note ->
                            Surface(
                                shape = RoundedCornerShape(16.dp),
                                color = if (note.pinned) cs.primaryContainer else cs.surfaceContainer,
                                modifier = Modifier.fillMaxWidth()
                            ) {
                                Row(
                                    modifier = Modifier.padding(start = 16.dp, end = 6.dp, top = 12.dp, bottom = 12.dp),
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Column(modifier = Modifier.weight(1f)) {
                                        Text(note.text, style = MaterialTheme.typography.bodyLarge)
                                        if (note.createdAt.isNotBlank()) {
                                            Spacer(modifier = Modifier.height(2.dp))
                                            Text(
                                                note.createdAt,
                                                style = MaterialTheme.typography.bodySmall,
                                                color = cs.onSurfaceVariant
                                            )
                                        }
                                    }
                                    IconButton(onClick = { onToggleNotePin(note.id) }) {
                                        Icon(
                                            if (note.pinned) Icons.Rounded.PushPin else Icons.Outlined.PushPin,
                                            contentDescription = if (note.pinned) strings.unpin else strings.pin
                                        )
                                    }
                                    IconButton(onClick = { onConvertNoteToTask(note.id) }) {
                                        Icon(Icons.Outlined.AddTask, contentDescription = strings.makeTask)
                                    }
                                    IconButton(onClick = { pendingDeleteNoteId = note.id }) {
                                        Icon(Icons.Outlined.Close, contentDescription = null)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    pendingDeleteTaskId?.let { id ->
        val title = state.tasks.firstOrNull { it.id == id }?.title
        val body = if (title != null) "$title\n${strings.deleteTaskBody}" else strings.deleteTaskBody
        FullFokusConfirmDialog(
            title = strings.deleteTaskTitle,
            body = body,
            confirmLabel = strings.deleteAction,
            cancelLabel = strings.cancel,
            isDanger = true,
            onConfirm = {
                pendingDeleteTaskId = null
                onDeleteTask(id)
            },
            onDismiss = { pendingDeleteTaskId = null }
        )
    }

    pendingDeleteGoalId?.let { id ->
        val title = state.goals.firstOrNull { it.id == id }?.title
        val body = if (title != null) "$title\n${strings.deleteGoalBody}" else strings.deleteGoalBody
        FullFokusConfirmDialog(
            title = strings.deleteGoalTitle,
            body = body,
            confirmLabel = strings.deleteAction,
            cancelLabel = strings.cancel,
            isDanger = true,
            onConfirm = {
                pendingDeleteGoalId = null
                onDeleteGoal(id)
            },
            onDismiss = { pendingDeleteGoalId = null }
        )
    }

    pendingDeleteNoteId?.let { id ->
        FullFokusConfirmDialog(
            title = strings.deleteNoteTitle,
            body = strings.deleteNoteBody,
            confirmLabel = strings.deleteAction,
            cancelLabel = strings.cancel,
            isDanger = true,
            onConfirm = {
                pendingDeleteNoteId = null
                onDeleteNote(id)
            },
            onDismiss = { pendingDeleteNoteId = null }
        )
    }

    if (showClearDoneConfirm) {
        FullFokusConfirmDialog(
            title = strings.clearDoneTitle,
            body = strings.clearDoneBody,
            confirmLabel = strings.deleteAction,
            cancelLabel = strings.cancel,
            isDanger = true,
            onConfirm = {
                showClearDoneConfirm = false
                onClearDone()
            },
            onDismiss = { showClearDoneConfirm = false }
        )
    }
}

@Composable
private fun EmptyPlaceholder(text: String) {
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 48.dp),
        contentAlignment = Alignment.Center
    ) {
        Text(
            text = text,
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
    }
}
