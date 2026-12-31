package com.karsney.fullfokus.service

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.SystemClock
import androidx.core.app.NotificationCompat
import com.karsney.fullfokus.MainActivity
import com.karsney.fullfokus.R
import com.karsney.fullfokus.audio.AmbientAudioEngine
import com.karsney.fullfokus.i18n.stringsFor
import com.karsney.fullfokus.model.AppLang
import com.karsney.fullfokus.model.TimerMode
import com.karsney.fullfokus.model.TimerSnapshot
import com.karsney.fullfokus.model.computeFlowBreakMin
import com.karsney.fullfokus.model.formatMmSs
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

data class ServiceCompletionEvent(
    val id: Long,
    val modeFinished: TimerMode,
    val focusedMinutes: Int,
    val natural: Boolean
)

class FocusTimerService : Service() {
    private val handler = Handler(Looper.getMainLooper())
    private lateinit var dndController: DndController
    private val audioEngine = AmbientAudioEngine()

    private var mode: TimerMode = TimerMode.FOCUS
    private var isRunning: Boolean = false
    private var remainingSecs: Long = 25L * 60L
    private var totalSecs: Long = 25L * 60L
    private var inOverrun: Boolean = false
    private var overrunSecs: Long = 0L
    private var sessionElapsedSecs: Long = 0L

    private var focusMinCfg: Int = 25
    private var shortBreakMinCfg: Int = 5
    private var longBreakMinCfg: Int = 15
    private var longBreakIntervalCfg: Int = 4
    private var completedFocusToday: Int = 0
    private var flowModeCfg: Boolean = true
    private var autoStartCfg: Boolean = false
    private var autoDndCfg: Boolean = false
    private var chimeCfg: Boolean = true
    private var langCfg: AppLang = AppLang.TR
    private var activeTaskTitle: String = ""
    private var activeTaskColorIdx: Int = 0
    private var rainVol: Float = 0f
    private var brownVol: Float = 0f
    private var roomVol: Float = 0f
    private var soundMuted: Boolean = false

    private var lastTickElapsedMs: Long = 0L
    private var lastNotifSecond: Long = -1L

    private val ticker = object : Runnable {
        override fun run() {
            if (!isRunning) return
            val now = SystemClock.elapsedRealtime()
            val deltaSecs = ((now - lastTickElapsedMs) / 1000L).coerceAtLeast(0L)
            if (deltaSecs > 0L) {
                lastTickElapsedMs += deltaSecs * 1000L
                advance(deltaSecs)
            }
            emitSnapshot()
            updateNotificationIfNeeded()
            if (isRunning) {
                handler.postDelayed(this, 250L)
            }
        }
    }

    override fun onCreate() {
        super.onCreate()
        dndController = DndController(this)
        ensureChannels()
        audioEngine.setLevels(rainVol, brownVol, roomVol, soundMuted)
        emitSnapshot()
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent != null) {
            applyConfigExtras(intent)
        }
        when (intent?.action) {
            ACTION_SYNC_CONFIG -> {
                audioEngine.setLevels(rainVol, brownVol, roomVol, soundMuted)
                if (!isRunning && !inOverrun && sessionElapsedSecs == 0L) {
                    totalSecs = modeDurationSecs(mode)
                    remainingSecs = totalSecs
                }
                emitSnapshot()
                if (isRunning) updateNotificationIfNeeded(force = true)
            }

            ACTION_TOGGLE_RUN -> {
                if (isRunning) pauseTimer() else startTimer()
            }

            ACTION_SET_MODE -> {
                val targetName = intent.getStringExtra(EXTRA_MODE) ?: TimerMode.FOCUS.name
                val target = runCatching { TimerMode.valueOf(targetName) }.getOrDefault(TimerMode.FOCUS)
                switchMode(target)
            }

            ACTION_RESET -> {
                resetTimer()
            }

            ACTION_SKIP -> {
                finishCurrentPhase(natural = false)
            }

            ACTION_FINISH_FLOW -> {
                finishFlowAndBreak()
            }

            ACTION_TEST_CHIME -> {
                audioEngine.playFocusDoneChime()
            }

            ACTION_TOGGLE_DND -> {
                dndController.toggleManual()
                emitSnapshot()
            }

            ACTION_STOP_SERVICE -> {
                pauseTimer()
                stopForegroundCompat()
                stopSelf()
            }
        }
        return START_STICKY
    }

    override fun onDestroy() {
        handler.removeCallbacks(ticker)
        dndController.restorePreviousFilter()
        audioEngine.release()
        super.onDestroy()
    }

    private fun applyConfigExtras(intent: Intent) {
        if (intent.hasExtra(EXTRA_FOCUS_MIN)) focusMinCfg = intent.getIntExtra(EXTRA_FOCUS_MIN, focusMinCfg)
        if (intent.hasExtra(EXTRA_SHORT_MIN)) shortBreakMinCfg = intent.getIntExtra(EXTRA_SHORT_MIN, shortBreakMinCfg)
        if (intent.hasExtra(EXTRA_LONG_MIN)) longBreakMinCfg = intent.getIntExtra(EXTRA_LONG_MIN, longBreakMinCfg)
        if (intent.hasExtra(EXTRA_INTERVAL)) longBreakIntervalCfg = intent.getIntExtra(EXTRA_INTERVAL, longBreakIntervalCfg)
        if (intent.hasExtra(EXTRA_TODAY_COUNT)) completedFocusToday = intent.getIntExtra(EXTRA_TODAY_COUNT, completedFocusToday)
        if (intent.hasExtra(EXTRA_FLOW_MODE)) flowModeCfg = intent.getBooleanExtra(EXTRA_FLOW_MODE, flowModeCfg)
        if (intent.hasExtra(EXTRA_AUTO_START)) autoStartCfg = intent.getBooleanExtra(EXTRA_AUTO_START, autoStartCfg)
        if (intent.hasExtra(EXTRA_AUTO_DND)) autoDndCfg = intent.getBooleanExtra(EXTRA_AUTO_DND, autoDndCfg)
        if (intent.hasExtra(EXTRA_CHIME)) chimeCfg = intent.getBooleanExtra(EXTRA_CHIME, chimeCfg)
        if (intent.hasExtra(EXTRA_LANG)) langCfg = AppLang.fromCode(intent.getStringExtra(EXTRA_LANG))
        if (intent.hasExtra(EXTRA_TASK_TITLE)) activeTaskTitle = intent.getStringExtra(EXTRA_TASK_TITLE) ?: ""
        if (intent.hasExtra(EXTRA_TASK_COLOR)) activeTaskColorIdx = intent.getIntExtra(EXTRA_TASK_COLOR, 0)
        if (intent.hasExtra(EXTRA_RAIN)) rainVol = intent.getFloatExtra(EXTRA_RAIN, rainVol)
        if (intent.hasExtra(EXTRA_BROWN)) brownVol = intent.getFloatExtra(EXTRA_BROWN, brownVol)
        if (intent.hasExtra(EXTRA_ROOM)) roomVol = intent.getFloatExtra(EXTRA_ROOM, roomVol)
        if (intent.hasExtra(EXTRA_MUTED)) soundMuted = intent.getBooleanExtra(EXTRA_MUTED, soundMuted)
    }

    private fun modeDurationSecs(m: TimerMode): Long = when (m) {
        TimerMode.FOCUS -> focusMinCfg.coerceAtLeast(1) * 60L
        TimerMode.SHORT_BREAK -> shortBreakMinCfg.coerceAtLeast(1) * 60L
        TimerMode.LONG_BREAK -> longBreakMinCfg.coerceAtLeast(1) * 60L
    }

    private fun nextModeAfterFocus(): TimerMode {
        val nextCount = completedFocusToday + 1
        return if (longBreakIntervalCfg > 0 && nextCount % longBreakIntervalCfg == 0) {
            TimerMode.LONG_BREAK
        } else {
            TimerMode.SHORT_BREAK
        }
    }

    private fun startTimer() {
        if (!inOverrun && remainingSecs <= 0L) {
            totalSecs = modeDurationSecs(mode)
            remainingSecs = totalSecs
        }
        isRunning = true
        lastTickElapsedMs = SystemClock.elapsedRealtime()

        if (mode == TimerMode.FOCUS) {
            if (autoDndCfg) dndController.enablePriorityDnd()
            audioEngine.setLevels(rainVol, brownVol, roomVol, soundMuted)
            audioEngine.setAmbientActive(true)
        } else {
            audioEngine.setAmbientActive(false)
            if (autoDndCfg) dndController.restorePreviousFilter()
        }

        startForegroundCompat(buildNotification())
        handler.removeCallbacks(ticker)
        handler.postDelayed(ticker, 250L)
        emitSnapshot()
    }

    private fun pauseTimer() {
        isRunning = false
        handler.removeCallbacks(ticker)
        audioEngine.setAmbientActive(false)
        if (autoDndCfg) dndController.restorePreviousFilter()
        emitSnapshot()
        updateNotificationIfNeeded(force = true)
    }

    private fun switchMode(target: TimerMode) {
        if (mode == TimerMode.FOCUS && target != TimerMode.FOCUS && sessionElapsedSecs >= 60L) {
            emitCompletion(TimerMode.FOCUS, (sessionElapsedSecs / 60L).toInt(), natural = false)
        }
        pauseTimer()
        mode = target
        inOverrun = false
        overrunSecs = 0L
        sessionElapsedSecs = 0L
        totalSecs = modeDurationSecs(target)
        remainingSecs = totalSecs
        emitSnapshot()
        stopForegroundCompat()
    }

    private fun resetTimer() {
        if (mode == TimerMode.FOCUS && sessionElapsedSecs >= 60L) {
            emitCompletion(TimerMode.FOCUS, (sessionElapsedSecs / 60L).toInt(), natural = false)
        }
        pauseTimer()
        inOverrun = false
        overrunSecs = 0L
        sessionElapsedSecs = 0L
        totalSecs = modeDurationSecs(mode)
        remainingSecs = totalSecs
        emitSnapshot()
        stopForegroundCompat()
    }

    private fun advance(deltaSecs: Long) {
        if (mode == TimerMode.FOCUS) {
            sessionElapsedSecs += deltaSecs
        }
        if (inOverrun) {
            overrunSecs += deltaSecs
            return
        }
        remainingSecs -= deltaSecs
        if (remainingSecs <= 0L) {
            if (mode == TimerMode.FOCUS && flowModeCfg) {
                inOverrun = true
                overrunSecs = (-remainingSecs).coerceAtLeast(0L)
                remainingSecs = 0L
                if (chimeCfg) audioEngine.playFocusDoneChime()
                showCompletionNotification(TimerMode.FOCUS)
            } else {
                finishCurrentPhase(natural = true)
            }
        }
    }

    private fun finishFlowAndBreak() {
        val overrun = overrunSecs
        val focusedMin = (sessionElapsedSecs.coerceAtLeast(totalSecs + overrun) / 60L).toInt().coerceAtLeast(1)
        emitCompletion(TimerMode.FOCUS, focusedMin, natural = true)
        completedFocusToday += 1

        val next = nextModeAfterFocus()
        val breakMin = when (next) {
            TimerMode.SHORT_BREAK -> computeFlowBreakMin(shortBreakMinCfg, overrun, 45)
            TimerMode.LONG_BREAK -> computeFlowBreakMin(longBreakMinCfg, overrun, 60)
            TimerMode.FOCUS -> focusMinCfg
        }

        mode = next
        inOverrun = false
        overrunSecs = 0L
        sessionElapsedSecs = 0L
        totalSecs = breakMin * 60L
        remainingSecs = totalSecs
        audioEngine.setAmbientActive(false)
        if (autoDndCfg) dndController.restorePreviousFilter()

        if (autoStartCfg) {
            startTimer()
        } else {
            pauseTimer()
            stopForegroundCompat()
        }
    }

    private fun finishCurrentPhase(natural: Boolean) {
        val finishedMode = mode
        if (finishedMode == TimerMode.FOCUS) {
            val mins = if (natural) {
                (sessionElapsedSecs.coerceAtLeast(totalSecs) / 60L).toInt().coerceAtLeast(1)
            } else {
                (sessionElapsedSecs / 60L).toInt()
            }
            if (mins > 0) {
                emitCompletion(TimerMode.FOCUS, mins, natural = natural)
                completedFocusToday += 1
            }
            if (natural && chimeCfg) audioEngine.playFocusDoneChime()
            if (natural) showCompletionNotification(TimerMode.FOCUS)
            mode = nextModeAfterFocus()
        } else {
            if (natural && chimeCfg) audioEngine.playBreakDoneChime()
            if (natural) showCompletionNotification(finishedMode)
            mode = TimerMode.FOCUS
        }

        inOverrun = false
        overrunSecs = 0L
        sessionElapsedSecs = 0L
        totalSecs = modeDurationSecs(mode)
        remainingSecs = totalSecs

        if (natural && autoStartCfg) {
            startTimer()
        } else {
            pauseTimer()
            stopForegroundCompat()
        }
    }

    private fun emitCompletion(finishedMode: TimerMode, focusedMin: Int, natural: Boolean) {
        _completionEvent.value = ServiceCompletionEvent(
            id = SystemClock.elapsedRealtimeNanos(),
            modeFinished = finishedMode,
            focusedMinutes = focusedMin,
            natural = natural
        )
    }

    private fun emitSnapshot() {
        _snapshot.value = TimerSnapshot(
            mode = mode,
            isRunning = isRunning,
            remainingSecs = remainingSecs,
            totalSecs = totalSecs,
            inOverrun = inOverrun,
            overrunSecs = overrunSecs,
            sessionElapsedSecs = sessionElapsedSecs,
            dndActive = dndController.isDndActive(),
            activeTaskTitle = activeTaskTitle,
            activeTaskColorIdx = activeTaskColorIdx
        )
    }

    private fun ensureChannels() {
        val nm = getSystemService(NotificationManager::class.java) ?: return
        val s = stringsFor(langCfg)
        val timerChannel = NotificationChannel(
            CHANNEL_TIMER,
            s.notifChannelTimer,
            NotificationManager.IMPORTANCE_LOW
        ).apply {
            setShowBadge(false)
        }
        val doneChannel = NotificationChannel(
            CHANNEL_DONE,
            s.notifChannelDone,
            NotificationManager.IMPORTANCE_HIGH
        )
        nm.createNotificationChannel(timerChannel)
        nm.createNotificationChannel(doneChannel)
    }

    private fun buildNotification(): Notification {
        val s = stringsFor(langCfg)
        val timeText = if (inOverrun) "+${formatMmSs(overrunSecs)}" else formatMmSs(remainingSecs)
        val modeLabel = when (mode) {
            TimerMode.FOCUS -> if (inOverrun) s.flowRunning else s.modeFocus
            TimerMode.SHORT_BREAK -> s.modeShort
            TimerMode.LONG_BREAK -> s.modeLong
        }
        val contentTitle = "$timeText  $modeLabel"
        val contentText = activeTaskTitle.ifBlank { s.unnamed }

        val openIntent = PendingIntent.getActivity(
            this,
            10,
            Intent(this, MainActivity::class.java).apply {
                flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
            },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )

        val builder = NotificationCompat.Builder(this, CHANNEL_TIMER)
            .setSmallIcon(R.drawable.ic_stat_focus)
            .setContentTitle(contentTitle)
            .setContentText(contentText)
            .setContentIntent(openIntent)
            .setOngoing(isRunning)
            .setOnlyAlertOnce(true)
            .setSilent(true)
            .setCategory(NotificationCompat.CATEGORY_PROGRESS)

        if (inOverrun) {
            builder.addAction(
                0,
                s.takeBreak,
                servicePendingIntent(ACTION_FINISH_FLOW, 21)
            )
        } else {
            builder.addAction(
                0,
                if (isRunning) s.pause else s.resume,
                servicePendingIntent(ACTION_TOGGLE_RUN, 22)
            )
        }
        builder.addAction(0, s.notifStop, servicePendingIntent(ACTION_STOP_SERVICE, 23))
        return builder.build()
    }

    private fun updateNotificationIfNeeded(force: Boolean = false) {
        val marker = if (inOverrun) -overrunSecs else remainingSecs
        if (!force && marker == lastNotifSecond) return
        lastNotifSecond = marker
        val nm = getSystemService(NotificationManager::class.java) ?: return
        nm.notify(NOTIF_ID_TIMER, buildNotification())
    }

    private fun showCompletionNotification(finishedMode: TimerMode) {
        val s = stringsFor(langCfg)
        val title = if (finishedMode == TimerMode.FOCUS) s.notifFocusDoneTitle else s.notifBreakDoneTitle
        val body = if (finishedMode == TimerMode.FOCUS && flowModeCfg) {
            s.toastFlowStarted
        } else {
            activeTaskTitle.ifBlank { s.unnamed }
        }
        val openIntent = PendingIntent.getActivity(
            this,
            30,
            Intent(this, MainActivity::class.java),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        val notif = NotificationCompat.Builder(this, CHANNEL_DONE)
            .setSmallIcon(R.drawable.ic_stat_focus)
            .setContentTitle(title)
            .setContentText(body)
            .setContentIntent(openIntent)
            .setAutoCancel(true)
            .build()
        getSystemService(NotificationManager::class.java)?.notify(NOTIF_ID_DONE, notif)
    }

    private fun servicePendingIntent(action: String, code: Int): PendingIntent {
        val intent = Intent(this, FocusTimerService::class.java).apply { this.action = action }
        return PendingIntent.getService(
            this,
            code,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
    }

    private fun startForegroundCompat(notification: Notification) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            startForeground(
                NOTIF_ID_TIMER,
                notification,
                ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE
            )
        } else {
            startForeground(NOTIF_ID_TIMER, notification)
        }
    }

    private fun stopForegroundCompat() {
        stopForeground(STOP_FOREGROUND_REMOVE)
    }

    companion object {
        private const val CHANNEL_TIMER = "focus_timer_channel"
        private const val CHANNEL_DONE = "focus_done_channel"
        private const val NOTIF_ID_TIMER = 1001
        private const val NOTIF_ID_DONE = 1002

        const val ACTION_SYNC_CONFIG = "com.karsney.fullfokus.SYNC_CONFIG"
        const val ACTION_TOGGLE_RUN = "com.karsney.fullfokus.TOGGLE_RUN"
        const val ACTION_SET_MODE = "com.karsney.fullfokus.SET_MODE"
        const val ACTION_RESET = "com.karsney.fullfokus.RESET"
        const val ACTION_SKIP = "com.karsney.fullfokus.SKIP"
        const val ACTION_FINISH_FLOW = "com.karsney.fullfokus.FINISH_FLOW"
        const val ACTION_TEST_CHIME = "com.karsney.fullfokus.TEST_CHIME"
        const val ACTION_TOGGLE_DND = "com.karsney.fullfokus.TOGGLE_DND"
        const val ACTION_STOP_SERVICE = "com.karsney.fullfokus.STOP_SERVICE"

        const val EXTRA_FOCUS_MIN = "focus_min"
        const val EXTRA_SHORT_MIN = "short_min"
        const val EXTRA_LONG_MIN = "long_min"
        const val EXTRA_INTERVAL = "interval"
        const val EXTRA_TODAY_COUNT = "today_count"
        const val EXTRA_FLOW_MODE = "flow_mode"
        const val EXTRA_AUTO_START = "auto_start"
        const val EXTRA_AUTO_DND = "auto_dnd"
        const val EXTRA_CHIME = "chime"
        const val EXTRA_LANG = "lang"
        const val EXTRA_TASK_TITLE = "task_title"
        const val EXTRA_TASK_COLOR = "task_color"
        const val EXTRA_RAIN = "rain"
        const val EXTRA_BROWN = "brown"
        const val EXTRA_ROOM = "room"
        const val EXTRA_MUTED = "muted"
        const val EXTRA_MODE = "mode"

        private val _snapshot = MutableStateFlow(TimerSnapshot())
        val snapshot: StateFlow<TimerSnapshot> = _snapshot.asStateFlow()

        private val _completionEvent = MutableStateFlow<ServiceCompletionEvent?>(null)
        val completionEvent: StateFlow<ServiceCompletionEvent?> = _completionEvent.asStateFlow()

        fun clearCompletionEvent() {
            _completionEvent.value = null
        }

        fun sendAction(
            context: Context,
            action: String,
            configure: (Intent.() -> Unit)? = null
        ) {
            val intent = Intent(context, FocusTimerService::class.java).apply {
                this.action = action
                configure?.invoke(this)
            }
            runCatching {
                if (action == ACTION_TOGGLE_RUN) {
                    context.startForegroundService(intent)
                } else {
                    context.startService(intent)
                }
            }
        }
    }
}
