package com.karsney.fullfokus.service

import android.app.NotificationManager
import android.content.Context
import android.content.Intent
import android.provider.Settings

class DndController(private val context: Context) {
    private val notificationManager: NotificationManager?
        get() = context.getSystemService(NotificationManager::class.java)

    private var savedFilter: Int? = null

    fun hasPolicyAccess(): Boolean =
        notificationManager?.isNotificationPolicyAccessGranted == true

    fun isDndActive(): Boolean {
        val filter = notificationManager?.currentInterruptionFilter ?: return false
        return filter != NotificationManager.INTERRUPTION_FILTER_ALL
    }

    fun enablePriorityDnd(): Boolean {
        val nm = notificationManager ?: return false
        if (!nm.isNotificationPolicyAccessGranted) return false
        if (savedFilter == null) {
            savedFilter = nm.currentInterruptionFilter
        }
        return runCatching {
            nm.setInterruptionFilter(NotificationManager.INTERRUPTION_FILTER_PRIORITY)
            true
        }.getOrDefault(false)
    }

    fun restorePreviousFilter() {
        val nm = notificationManager ?: return
        if (!nm.isNotificationPolicyAccessGranted) {
            savedFilter = null
            return
        }
        val prev = savedFilter ?: NotificationManager.INTERRUPTION_FILTER_ALL
        runCatching {
            nm.setInterruptionFilter(prev)
        }
        savedFilter = null
    }

    fun toggleManual(): Boolean? {
        val nm = notificationManager ?: return null
        if (!nm.isNotificationPolicyAccessGranted) return null
        return if (isDndActive()) {
            restorePreviousFilter()
            false
        } else {
            enablePriorityDnd()
        }
    }

    companion object {
        fun openDndPermissionSettings(context: Context) {
            val intent = Intent(Settings.ACTION_NOTIFICATION_POLICY_ACCESS_SETTINGS).apply {
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            runCatching { context.startActivity(intent) }
        }
    }
}
