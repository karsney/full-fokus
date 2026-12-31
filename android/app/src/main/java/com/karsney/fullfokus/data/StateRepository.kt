package com.karsney.fullfokus.data

import android.content.Context
import com.karsney.fullfokus.model.AppLang
import com.karsney.fullfokus.model.AppSettings
import com.karsney.fullfokus.model.AppState
import com.karsney.fullfokus.model.ExamGoal
import com.karsney.fullfokus.model.NoteItem
import com.karsney.fullfokus.model.SessionEntry
import com.karsney.fullfokus.model.TaskItem
import com.karsney.fullfokus.model.ThemeId
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.time.LocalDate

class StateRepository(private val context: Context) {
    private val stateFile: File
        get() = File(context.filesDir, "state_v2.json")

    fun load(): AppState {
        val file = stateFile
        if (!file.exists()) return AppState()
        return runCatching {
            val raw = file.readText(Charsets.UTF_8)
            parseState(JSONObject(raw))
        }.getOrElse {
            runCatching {
                file.copyTo(File(context.filesDir, "state_v2.corrupt.json"), overwrite = true)
            }
            AppState()
        }
    }

    fun save(state: AppState) {
        val cutoff = LocalDate.now().minusDays(400).toString()
        val trimmed = state.copy(
            sessions = state.sessions.filter { it.date >= cutoff }
        )
        val json = encodeState(trimmed).toString(2)
        val dir = context.filesDir
        if (!dir.exists()) dir.mkdirs()
        val tmp = File(dir, "state_v2.json.tmp")
        val target = stateFile
        tmp.writeText(json, Charsets.UTF_8)
        if (!tmp.renameTo(target)) {
            target.writeText(json, Charsets.UTF_8)
            tmp.delete()
        }
    }

    fun exportJson(state: AppState): String = encodeState(state).toString(2)

    private fun parseState(root: JSONObject): AppState {
        val s = root.optJSONObject("settings") ?: JSONObject()
        val settings = AppSettings(
            lang = AppLang.fromCode(s.optString("lang", "Tr")),
            theme = ThemeId.fromStorage(s.optString("theme", "Lav")),
            focusMin = s.optInt("focus_min", 25).coerceIn(1, 180),
            shortBreakMin = s.optInt("short_break_min", 5).coerceIn(1, 60),
            longBreakMin = s.optInt("long_break_min", 15).coerceIn(1, 90),
            longBreakInterval = s.optInt("long_break_interval", 4).coerceIn(2, 12),
            flowMode = s.optBoolean("flow_mode", true),
            autoStart = s.optBoolean("auto_start", false),
            autoDnd = s.optBoolean("auto_dnd", false),
            chimeEnabled = s.optBoolean("chime_enabled", true),
            rainVol = s.optDouble("rain_vol", 0.0).toFloat().coerceIn(0f, 1f),
            brownVol = s.optDouble("brown_vol", 0.0).toFloat().coerceIn(0f, 1f),
            roomVol = s.optDouble("room_vol", 0.0).toFloat().coerceIn(0f, 1f),
            soundMuted = s.optBoolean("sound_muted", false)
        )

        val tasksArr = root.optJSONArray("tasks") ?: JSONArray()
        val tasks = buildList {
            for (i in 0 until tasksArr.length()) {
                val obj = tasksArr.optJSONObject(i) ?: continue
                add(
                    TaskItem(
                        id = obj.optLong("id"),
                        title = obj.optString("title"),
                        done = obj.optBoolean("done", false),
                        focusedMinutes = obj.optInt("focused_minutes", 0),
                        colorIdx = obj.optInt("color_idx", 0),
                        targetSessions = obj.optInt("target_sessions", 2).coerceAtLeast(1),
                        completedSessions = obj.optInt("completed_sessions", 0)
                    )
                )
            }
        }

        val goalsArr = root.optJSONArray("goals") ?: JSONArray()
        val goals = buildList {
            for (i in 0 until goalsArr.length()) {
                val obj = goalsArr.optJSONObject(i) ?: continue
                add(
                    ExamGoal(
                        id = obj.optLong("id"),
                        title = obj.optString("title"),
                        date = obj.optString("date"),
                        targetHours = obj.optInt("target_hours", 10).coerceAtLeast(1),
                        colorIdx = obj.optInt("color_idx", 0)
                    )
                )
            }
        }

        val notesArr = root.optJSONArray("notes") ?: JSONArray()
        val notes = buildList {
            for (i in 0 until notesArr.length()) {
                val obj = notesArr.optJSONObject(i) ?: continue
                add(
                    NoteItem(
                        id = obj.optLong("id"),
                        text = obj.optString("text"),
                        pinned = obj.optBoolean("pinned", false),
                        createdAt = obj.optString("created_at", "")
                    )
                )
            }
        }

        val sessionsArr = root.optJSONArray("sessions") ?: JSONArray()
        val sessions = buildList {
            for (i in 0 until sessionsArr.length()) {
                val obj = sessionsArr.optJSONObject(i) ?: continue
                add(
                    SessionEntry(
                        id = obj.optLong("id"),
                        date = obj.optString("date"),
                        finishedAt = obj.optString("finished_at", ""),
                        hour = obj.optInt("hour", 12).coerceIn(0, 23),
                        minutes = obj.optInt("minutes", 0).coerceAtLeast(0),
                        subject = obj.optString("subject", ""),
                        colorIdx = obj.optInt("color_idx", 0),
                        taskId = if (obj.isNull("task_id")) null else obj.optLong("task_id")
                    )
                )
            }
        }

        val activeTaskId = if (root.isNull("active_task_id") || !root.has("active_task_id")) {
            null
        } else {
            root.optLong("active_task_id")
        }

        return AppState(
            settings = settings,
            nextId = root.optLong("next_id", 1L).coerceAtLeast(1L),
            tasks = tasks,
            goals = goals,
            activeTaskId = activeTaskId,
            notes = notes,
            sessions = sessions
        )
    }

    private fun encodeState(state: AppState): JSONObject {
        val root = JSONObject()
        val s = state.settings
        root.put(
            "settings",
            JSONObject().apply {
                put("lang", s.lang.code)
                put("theme", s.theme.storageName)
                put("focus_min", s.focusMin)
                put("short_break_min", s.shortBreakMin)
                put("long_break_min", s.longBreakMin)
                put("long_break_interval", s.longBreakInterval)
                put("flow_mode", s.flowMode)
                put("auto_start", s.autoStart)
                put("auto_dnd", s.autoDnd)
                put("chime_enabled", s.chimeEnabled)
                put("rain_vol", s.rainVol.toDouble())
                put("brown_vol", s.brownVol.toDouble())
                put("room_vol", s.roomVol.toDouble())
                put("sound_muted", s.soundMuted)
            }
        )
        root.put("next_id", state.nextId)
        root.put(
            "active_task_id",
            if (state.activeTaskId == null) JSONObject.NULL else state.activeTaskId
        )

        root.put(
            "tasks",
            JSONArray().apply {
                state.tasks.forEach { t ->
                    put(
                        JSONObject().apply {
                            put("id", t.id)
                            put("title", t.title)
                            put("done", t.done)
                            put("focused_minutes", t.focusedMinutes)
                            put("color_idx", t.colorIdx)
                            put("target_sessions", t.targetSessions)
                            put("completed_sessions", t.completedSessions)
                        }
                    )
                }
            }
        )

        root.put(
            "goals",
            JSONArray().apply {
                state.goals.forEach { g ->
                    put(
                        JSONObject().apply {
                            put("id", g.id)
                            put("title", g.title)
                            put("date", g.date)
                            put("target_hours", g.targetHours)
                            put("color_idx", g.colorIdx)
                        }
                    )
                }
            }
        )

        root.put(
            "notes",
            JSONArray().apply {
                state.notes.forEach { n ->
                    put(
                        JSONObject().apply {
                            put("id", n.id)
                            put("text", n.text)
                            put("pinned", n.pinned)
                            put("created_at", n.createdAt)
                        }
                    )
                }
            }
        )

        root.put(
            "sessions",
            JSONArray().apply {
                state.sessions.forEach { e ->
                    put(
                        JSONObject().apply {
                            put("id", e.id)
                            put("date", e.date)
                            put("finished_at", e.finishedAt)
                            put("hour", e.hour)
                            put("minutes", e.minutes)
                            put("subject", e.subject)
                            put("color_idx", e.colorIdx)
                            put("task_id", if (e.taskId == null) JSONObject.NULL else e.taskId)
                        }
                    )
                }
            }
        )
        return root
    }
}
