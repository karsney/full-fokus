package com.karsney.fullfokus.model

import java.time.LocalDate
import java.time.LocalTime
import java.time.format.DateTimeFormatter

enum class AppLang(val code: String) {
    TR("Tr"),
    EN("En");

    companion object {
        fun fromCode(raw: String?): AppLang =
            entries.firstOrNull { it.code.equals(raw, ignoreCase = true) || it.name.equals(raw, ignoreCase = true) }
                ?: TR
    }
}

enum class ThemeId(val storageName: String) {
    LAV("Lav"),
    KAGIT("Kagit"),
    KETEN("Keten"),
    BUZ("Buz"),
    KOMUR("Komur"),
    ORMAN("Orman"),
    KAR("Kar");

    val isDark: Boolean
        get() = when (this) {
            LAV, KOMUR, ORMAN, KAR -> true
            KAGIT, KETEN, BUZ -> false
        }

    companion object {
        fun fromStorage(raw: String?): ThemeId =
            entries.firstOrNull { it.storageName.equals(raw, ignoreCase = true) || it.name.equals(raw, ignoreCase = true) }
                ?: LAV
    }
}

enum class TimerMode {
    FOCUS,
    SHORT_BREAK,
    LONG_BREAK
}

enum class StatsPeriod {
    DAY,
    WEEK,
    MONTH,
    YEAR
}

enum class TaskFilter {
    ALL,
    ACTIVE,
    DONE
}

enum class TasksTab {
    TASKS,
    GOALS,
    NOTES
}

data class TaskItem(
    val id: Long,
    val title: String,
    val done: Boolean = false,
    val focusedMinutes: Int = 0,
    val colorIdx: Int = 0,
    val targetSessions: Int = 2,
    val completedSessions: Int = 0
)

data class ExamGoal(
    val id: Long,
    val title: String,
    val date: String,
    val targetHours: Int,
    val colorIdx: Int = 0
)

data class NoteItem(
    val id: Long,
    val text: String,
    val pinned: Boolean = false,
    val createdAt: String = ""
)

data class SessionEntry(
    val id: Long,
    val date: String,
    val finishedAt: String,
    val hour: Int,
    val minutes: Int,
    val subject: String,
    val colorIdx: Int = 0,
    val taskId: Long? = null
)

data class AppSettings(
    val lang: AppLang = AppLang.TR,
    val theme: ThemeId = ThemeId.LAV,
    val focusMin: Int = 25,
    val shortBreakMin: Int = 5,
    val longBreakMin: Int = 15,
    val longBreakInterval: Int = 4,
    val flowMode: Boolean = true,
    val autoStart: Boolean = false,
    val autoDnd: Boolean = false,
    val chimeEnabled: Boolean = true,
    val rainVol: Float = 0f,
    val brownVol: Float = 0f,
    val roomVol: Float = 0f,
    val soundMuted: Boolean = false
)

data class AppState(
    val settings: AppSettings = AppSettings(),
    val nextId: Long = 1L,
    val tasks: List<TaskItem> = emptyList(),
    val goals: List<ExamGoal> = emptyList(),
    val activeTaskId: Long? = null,
    val notes: List<NoteItem> = emptyList(),
    val sessions: List<SessionEntry> = emptyList()
)

data class TimerSnapshot(
    val mode: TimerMode = TimerMode.FOCUS,
    val isRunning: Boolean = false,
    val remainingSecs: Long = 25L * 60L,
    val totalSecs: Long = 25L * 60L,
    val inOverrun: Boolean = false,
    val overrunSecs: Long = 0L,
    val sessionElapsedSecs: Long = 0L,
    val dndActive: Boolean = false,
    val activeTaskTitle: String = "",
    val activeTaskColorIdx: Int = 0
)

fun computeFlowBreakMin(baseBreakMin: Int, overrunSecs: Long, maxBreakMin: Int): Int {
    val safeBase = baseBreakMin.coerceAtLeast(1)
    val safeMax = maxBreakMin.coerceAtLeast(safeBase)
    val bonus = (overrunSecs.coerceAtLeast(0L) / 300L).toInt()
    return (safeBase + bonus).coerceAtMost(safeMax)
}

fun formatMmSs(secs: Long): String {
    val clamped = secs.coerceAtLeast(0L)
    val mins = clamped / 60L
    val rem = clamped % 60L
    return "%02d:%02d".format(mins, rem)
}

fun formatDurationCompact(minutes: Int, hourUnit: String, minUnit: String): String {
    val safe = minutes.coerceAtLeast(0)
    return if (safe >= 60) {
        val h = safe / 60
        val m = safe % 60
        if (m == 0) "$h $hourUnit" else "$h $hourUnit $m $minUnit"
    } else {
        "$safe $minUnit"
    }
}

fun computeStreaks(sessions: List<SessionEntry>, today: LocalDate = LocalDate.now()): Pair<Int, Int> {
    val activeDates = sessions
        .asSequence()
        .filter { it.minutes > 0 }
        .mapNotNull { runCatching { LocalDate.parse(it.date) }.getOrNull() }
        .toSortedSet()

    if (activeDates.isEmpty()) return 0 to 0

    var current = 0
    var probe = if (activeDates.contains(today)) today else today.minusDays(1)
    while (activeDates.contains(probe)) {
        current += 1
        probe = probe.minusDays(1)
    }

    var best = 0
    var run = 0
    var prev: LocalDate? = null
    for (date in activeDates) {
        run = if (prev != null && prev.plusDays(1) == date) run + 1 else 1
        if (run > best) best = run
        prev = date
    }

    return current to best
}

fun todayKey(): String = LocalDate.now().format(DateTimeFormatter.ISO_LOCAL_DATE)

fun currentClockHhMm(): String = LocalTime.now().format(DateTimeFormatter.ofPattern("HH:mm"))

fun currentHour(): Int = LocalTime.now().hour
