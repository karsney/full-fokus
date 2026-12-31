package com.karsney.fullfokus.viewmodel

import android.app.Application
import android.content.Intent
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.karsney.fullfokus.data.StateRepository
import com.karsney.fullfokus.i18n.stringsFor
import com.karsney.fullfokus.model.AppLang
import com.karsney.fullfokus.model.AppSettings
import com.karsney.fullfokus.model.AppState
import com.karsney.fullfokus.model.ExamGoal
import com.karsney.fullfokus.model.NoteItem
import com.karsney.fullfokus.model.SessionEntry
import com.karsney.fullfokus.model.TaskItem
import com.karsney.fullfokus.model.ThemeId
import com.karsney.fullfokus.model.TimerMode
import com.karsney.fullfokus.model.TimerSnapshot
import com.karsney.fullfokus.model.currentClockHhMm
import com.karsney.fullfokus.model.currentHour
import com.karsney.fullfokus.model.todayKey
import com.karsney.fullfokus.service.DndController
import com.karsney.fullfokus.service.FocusTimerService
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch

class FocusViewModel(application: Application) : AndroidViewModel(application) {
    private val repo = StateRepository(application)
    private val dndController = DndController(application)

    private val _state = MutableStateFlow(repo.load())
    val state: StateFlow<AppState> = _state.asStateFlow()

    val timer: StateFlow<TimerSnapshot> = FocusTimerService.snapshot

    private val _messages = MutableSharedFlow<String>(extraBufferCapacity = 4)
    val messages: SharedFlow<String> = _messages.asSharedFlow()

    private var lastCompletionId: Long = -1L

    init {
        syncServiceConfig()
        viewModelScope.launch {
            FocusTimerService.completionEvent.collect { event ->
                if (event != null && event.id != lastCompletionId) {
                    lastCompletionId = event.id
                    FocusTimerService.clearCompletionEvent()
                    if (event.modeFinished == TimerMode.FOCUS && event.focusedMinutes > 0) {
                        recordFocusSession(event.focusedMinutes, event.natural)
                    }
                }
            }
        }
    }

    fun hasDndAccess(): Boolean = dndController.hasPolicyAccess()

    fun openDndSettings() {
        DndController.openDndPermissionSettings(getApplication())
    }

    fun toggleRun() {
        syncServiceConfig()
        FocusTimerService.sendAction(getApplication(), FocusTimerService.ACTION_TOGGLE_RUN) {
            fillConfig(this)
        }
    }

    fun setMode(mode: TimerMode) {
        FocusTimerService.sendAction(getApplication(), FocusTimerService.ACTION_SET_MODE) {
            fillConfig(this)
            putExtra(FocusTimerService.EXTRA_MODE, mode.name)
        }
    }

    fun resetTimer() {
        FocusTimerService.sendAction(getApplication(), FocusTimerService.ACTION_RESET) {
            fillConfig(this)
        }
    }

    fun skipPhase() {
        FocusTimerService.sendAction(getApplication(), FocusTimerService.ACTION_SKIP) {
            fillConfig(this)
        }
    }

    fun finishFlowAndBreak() {
        FocusTimerService.sendAction(getApplication(), FocusTimerService.ACTION_FINISH_FLOW) {
            fillConfig(this)
        }
    }

    fun testChime() {
        FocusTimerService.sendAction(getApplication(), FocusTimerService.ACTION_TEST_CHIME)
    }

    fun toggleDndManual(): Boolean {
        if (!hasDndAccess()) {
            val s = stringsFor(_state.value.settings.lang)
            _messages.tryEmit(s.toastDndNeedAccess)
            return false
        }
        FocusTimerService.sendAction(getApplication(), FocusTimerService.ACTION_TOGGLE_DND) {
            fillConfig(this)
        }
        return true
    }

    fun updateSettings(transform: (AppSettings) -> AppSettings) {
        val cur = _state.value
        val updated = cur.copy(settings = transform(cur.settings))
        commitState(updated)
        syncServiceConfig()
    }

    fun setLanguage(lang: AppLang) = updateSettings { it.copy(lang = lang) }
    fun setTheme(theme: ThemeId) = updateSettings { it.copy(theme = theme) }

    fun addTask(title: String, colorIdx: Int, targetSessions: Int) {
        val clean = title.trim()
        if (clean.isEmpty()) return
        val cur = _state.value
        val id = cur.nextId
        val item = TaskItem(
            id = id,
            title = clean,
            colorIdx = colorIdx.coerceIn(0, 7),
            targetSessions = targetSessions.coerceIn(1, 16)
        )
        val active = cur.activeTaskId ?: id
        commitState(
            cur.copy(
                nextId = id + 1,
                tasks = listOf(item) + cur.tasks,
                activeTaskId = active
            )
        )
        syncServiceConfig()
        _messages.tryEmit(stringsFor(cur.settings.lang).toastTaskAdded)
    }

    fun selectTask(taskId: Long) {
        val cur = _state.value
        commitState(cur.copy(activeTaskId = taskId))
        syncServiceConfig()
    }

    fun toggleTaskDone(taskId: Long) {
        val cur = _state.value
        val updated = cur.tasks.map { if (it.id == taskId) it.copy(done = !it.done) else it }
        commitState(cur.copy(tasks = updated))
    }

    fun deleteTask(taskId: Long) {
        val cur = _state.value
        val updated = cur.tasks.filterNot { it.id == taskId }
        val nextActive = if (cur.activeTaskId == taskId) updated.firstOrNull()?.id else cur.activeTaskId
        commitState(cur.copy(tasks = updated, activeTaskId = nextActive))
        syncServiceConfig()
    }

    fun clearDoneTasks() {
        val cur = _state.value
        val updated = cur.tasks.filterNot { it.done }
        val nextActive = if (updated.any { it.id == cur.activeTaskId }) cur.activeTaskId else updated.firstOrNull()?.id
        commitState(cur.copy(tasks = updated, activeTaskId = nextActive))
        syncServiceConfig()
    }

    fun addGoal(title: String, date: String, targetHours: Int, colorIdx: Int) {
        val clean = title.trim()
        val cleanDate = date.trim()
        if (clean.isEmpty() || cleanDate.isEmpty()) return
        val cur = _state.value
        val id = cur.nextId
        val goal = ExamGoal(
            id = id,
            title = clean,
            date = cleanDate,
            targetHours = targetHours.coerceIn(1, 500),
            colorIdx = colorIdx.coerceIn(0, 7)
        )
        commitState(cur.copy(nextId = id + 1, goals = cur.goals + goal))
    }

    fun deleteGoal(goalId: Long) {
        val cur = _state.value
        commitState(cur.copy(goals = cur.goals.filterNot { it.id == goalId }))
    }

    fun addNote(text: String) {
        val clean = text.trim()
        if (clean.isEmpty()) return
        val cur = _state.value
        val id = cur.nextId
        val note = NoteItem(id = id, text = clean, pinned = false, createdAt = currentClockHhMm())
        commitState(cur.copy(nextId = id + 1, notes = listOf(note) + cur.notes))
    }

    fun toggleNotePin(noteId: Long) {
        val cur = _state.value
        val updated = cur.notes.map { if (it.id == noteId) it.copy(pinned = !it.pinned) else it }
            .sortedByDescending { it.pinned }
        commitState(cur.copy(notes = updated))
    }

    fun deleteNote(noteId: Long) {
        val cur = _state.value
        commitState(cur.copy(notes = cur.notes.filterNot { it.id == noteId }))
    }

    fun convertNoteToTask(noteId: Long) {
        val cur = _state.value
        val note = cur.notes.firstOrNull { it.id == noteId } ?: return
        addTask(note.text, colorIdx = 0, targetSessions = 1)
        deleteNote(noteId)
    }

    fun deleteSession(sessionId: Long) {
        val cur = _state.value
        val removed = cur.sessions.firstOrNull { it.id == sessionId } ?: return
        val s = stringsFor(cur.settings.lang)
        val remaining = cur.sessions.filterNot { it.id == sessionId }
        val updatedTasks = cur.tasks.map { t ->
            val matches = if (removed.taskId != null) {
                t.id == removed.taskId
            } else {
                t.title == removed.subject
            }
            if (matches) {
                t.copy(
                    focusedMinutes = (t.focusedMinutes - removed.minutes).coerceAtLeast(0),
                    completedSessions = (t.completedSessions - 1).coerceAtLeast(0)
                )
            } else {
                t
            }
        }
        commitState(cur.copy(tasks = updatedTasks, sessions = remaining))
        syncServiceConfig()
        _messages.tryEmit(s.toastDeleted)
    }

    fun exportBackupJson(): String = repo.exportJson(_state.value)

    fun shareBackupIntent(): Intent {
        val s = stringsFor(_state.value.settings.lang)
        val send = Intent(Intent.ACTION_SEND).apply {
            type = "application/json"
            putExtra(Intent.EXTRA_SUBJECT, s.exportedShareTitle)
            putExtra(Intent.EXTRA_TEXT, exportBackupJson())
        }
        return Intent.createChooser(send, s.exportedShareTitle)
    }

    private fun recordFocusSession(minutes: Int, natural: Boolean) {
        val cur = _state.value
        val s = stringsFor(cur.settings.lang)
        val active = cur.tasks.firstOrNull { it.id == cur.activeTaskId }
        val subject = active?.title ?: s.unnamed
        val colorIdx = active?.colorIdx ?: 0
        val id = cur.nextId

        val entry = SessionEntry(
            id = id,
            date = todayKey(),
            finishedAt = currentClockHhMm(),
            hour = currentHour(),
            minutes = minutes,
            subject = subject,
            colorIdx = colorIdx,
            taskId = active?.id
        )

        val updatedTasks = cur.tasks.map { t ->
            if (active != null && t.id == active.id) {
                t.copy(
                    focusedMinutes = t.focusedMinutes + minutes,
                    completedSessions = if (natural) t.completedSessions + 1 else t.completedSessions
                )
            } else {
                t
            }
        }

        commitState(
            cur.copy(
                nextId = id + 1,
                tasks = updatedTasks,
                sessions = listOf(entry) + cur.sessions
            )
        )
        _messages.tryEmit("$subject  $minutes ${s.minUnit} ${s.toastSaved}")
    }

    private fun commitState(updated: AppState) {
        _state.value = updated
        repo.save(updated)
    }

    private fun syncServiceConfig() {
        FocusTimerService.sendAction(getApplication(), FocusTimerService.ACTION_SYNC_CONFIG) {
            fillConfig(this)
        }
    }

    private fun fillConfig(intent: Intent) {
        val cur = _state.value
        val st = cur.settings
        val active = cur.tasks.firstOrNull { it.id == cur.activeTaskId }
        val today = todayKey()
        val todayCount = cur.sessions.count { it.date == today }

        intent.putExtra(FocusTimerService.EXTRA_FOCUS_MIN, st.focusMin)
        intent.putExtra(FocusTimerService.EXTRA_SHORT_MIN, st.shortBreakMin)
        intent.putExtra(FocusTimerService.EXTRA_LONG_MIN, st.longBreakMin)
        intent.putExtra(FocusTimerService.EXTRA_INTERVAL, st.longBreakInterval)
        intent.putExtra(FocusTimerService.EXTRA_TODAY_COUNT, todayCount)
        intent.putExtra(FocusTimerService.EXTRA_FLOW_MODE, st.flowMode)
        intent.putExtra(FocusTimerService.EXTRA_AUTO_START, st.autoStart)
        intent.putExtra(FocusTimerService.EXTRA_AUTO_DND, st.autoDnd)
        intent.putExtra(FocusTimerService.EXTRA_CHIME, st.chimeEnabled)
        intent.putExtra(FocusTimerService.EXTRA_LANG, st.lang.code)
        intent.putExtra(FocusTimerService.EXTRA_TASK_TITLE, active?.title ?: "")
        intent.putExtra(FocusTimerService.EXTRA_TASK_COLOR, active?.colorIdx ?: 0)
        intent.putExtra(FocusTimerService.EXTRA_RAIN, st.rainVol)
        intent.putExtra(FocusTimerService.EXTRA_BROWN, st.brownVol)
        intent.putExtra(FocusTimerService.EXTRA_ROOM, st.roomVol)
        intent.putExtra(FocusTimerService.EXTRA_MUTED, st.soundMuted)
    }
}
