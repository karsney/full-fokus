package com.karsney.fullfokus.ui

import android.Manifest
import android.content.pm.PackageManager
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.BarChart
import androidx.compose.material.icons.outlined.Checklist
import androidx.compose.material.icons.outlined.Settings
import androidx.compose.material.icons.outlined.Timer
import androidx.compose.material.icons.rounded.BarChart
import androidx.compose.material.icons.rounded.Checklist
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material.icons.rounded.Timer
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.karsney.fullfokus.i18n.stringsFor
import com.karsney.fullfokus.model.ThemeId
import com.karsney.fullfokus.ui.components.SnowOverlay
import com.karsney.fullfokus.ui.screens.FocusScreen
import com.karsney.fullfokus.ui.screens.SettingsScreen
import com.karsney.fullfokus.ui.screens.StatsScreen
import com.karsney.fullfokus.ui.screens.TasksScreen
import com.karsney.fullfokus.ui.theme.FullFokusTheme
import com.karsney.fullfokus.viewmodel.FocusViewModel

private enum class AppDest(
    val selectedIcon: ImageVector,
    val unselectedIcon: ImageVector
) {
    FOCUS(Icons.Rounded.Timer, Icons.Outlined.Timer),
    TASKS(Icons.Rounded.Checklist, Icons.Outlined.Checklist),
    STATS(Icons.Rounded.BarChart, Icons.Outlined.BarChart),
    SETTINGS(Icons.Rounded.Settings, Icons.Outlined.Settings)
}

@Composable
fun FullFokusApp(viewModel: FocusViewModel) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val timer by viewModel.timer.collectAsStateWithLifecycle()
    val s = stringsFor(state.settings.lang)
    val context = LocalContext.current

    var currentDest by rememberSaveable { mutableStateOf(AppDest.FOCUS) }
    val snackbarHostState = remember { SnackbarHostState() }

    val notifPermissionLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.RequestPermission()
    ) {
        viewModel.toggleRun()
    }

    LaunchedEffect(Unit) {
        viewModel.messages.collect { msg ->
            snackbarHostState.showSnackbar(msg)
        }
    }

    FullFokusTheme(themeId = state.settings.theme) {
        Scaffold(
            modifier = Modifier.fillMaxSize(),
            containerColor = MaterialTheme.colorScheme.background,
            contentWindowInsets = WindowInsets.safeDrawing,
            snackbarHost = { SnackbarHost(hostState = snackbarHostState) },
            bottomBar = {
                NavigationBar(
                    containerColor = MaterialTheme.colorScheme.surfaceContainer,
                    contentColor = MaterialTheme.colorScheme.onSurface
                ) {
                    AppDest.entries.forEach { dest ->
                        val selected = dest == currentDest
                        val label = when (dest) {
                            AppDest.FOCUS -> s.navFocus
                            AppDest.TASKS -> s.navTasks
                            AppDest.STATS -> s.navStats
                            AppDest.SETTINGS -> s.navSettings
                        }
                        NavigationBarItem(
                            selected = selected,
                            onClick = { currentDest = dest },
                            icon = {
                                Icon(
                                    imageVector = if (selected) dest.selectedIcon else dest.unselectedIcon,
                                    contentDescription = label
                                )
                            },
                            label = { Text(label, maxLines = 1) },
                            colors = NavigationBarItemDefaults.colors(
                                selectedIconColor = MaterialTheme.colorScheme.onPrimaryContainer,
                                selectedTextColor = MaterialTheme.colorScheme.onSurface,
                                indicatorColor = MaterialTheme.colorScheme.primaryContainer,
                                unselectedIconColor = MaterialTheme.colorScheme.onSurfaceVariant,
                                unselectedTextColor = MaterialTheme.colorScheme.onSurfaceVariant
                            )
                        )
                    }
                }
            }
        ) { innerPadding ->
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(innerPadding)
            ) {
                if (state.settings.theme == ThemeId.KAR) {
                    SnowOverlay(modifier = Modifier.fillMaxSize())
                }
                when (currentDest) {
                    AppDest.FOCUS -> FocusScreen(
                        state = state,
                        timer = timer,
                        strings = s,
                        onToggleRun = {
                            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
                                !timer.isRunning &&
                                ContextCompat.checkSelfPermission(
                                    context,
                                    Manifest.permission.POST_NOTIFICATIONS
                                ) != PackageManager.PERMISSION_GRANTED
                            ) {
                                notifPermissionLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
                            } else {
                                viewModel.toggleRun()
                            }
                        },
                        onSetMode = viewModel::setMode,
                        onReset = viewModel::resetTimer,
                        onSkip = viewModel::skipPhase,
                        onFinishFlow = viewModel::finishFlowAndBreak,
                        onSelectTask = viewModel::selectTask,
                        onQuickAddTask = { title -> viewModel.addTask(title, 0, 2) },
                        onUpdateAudio = { rain, brown, room, muted ->
                            viewModel.updateSettings {
                                it.copy(
                                    rainVol = rain,
                                    brownVol = brown,
                                    roomVol = room,
                                    soundMuted = muted
                                )
                            }
                        },
                        onToggleDnd = { viewModel.toggleDndManual() },
                        hasDndAccess = viewModel::hasDndAccess,
                        onOpenDndSettings = viewModel::openDndSettings
                    )

                    AppDest.TASKS -> TasksScreen(
                        state = state,
                        strings = s,
                        onSelectTask = {
                            viewModel.selectTask(it)
                            currentDest = AppDest.FOCUS
                        },
                        onAddTask = viewModel::addTask,
                        onToggleTaskDone = viewModel::toggleTaskDone,
                        onDeleteTask = viewModel::deleteTask,
                        onClearDone = viewModel::clearDoneTasks,
                        onAddGoal = viewModel::addGoal,
                        onDeleteGoal = viewModel::deleteGoal,
                        onAddNote = viewModel::addNote,
                        onToggleNotePin = viewModel::toggleNotePin,
                        onDeleteNote = viewModel::deleteNote,
                        onConvertNoteToTask = viewModel::convertNoteToTask
                    )

                    AppDest.STATS -> StatsScreen(
                        state = state,
                        strings = s,
                        onDeleteSession = viewModel::deleteSession
                    )

                    AppDest.SETTINGS -> SettingsScreen(
                        state = state,
                        strings = s,
                        hasDndAccess = viewModel::hasDndAccess,
                        onOpenDndSettings = viewModel::openDndSettings,
                        onSetLanguage = viewModel::setLanguage,
                        onSetTheme = viewModel::setTheme,
                        onUpdateSettings = viewModel::updateSettings,
                        onTestChime = viewModel::testChime,
                        onShareBackup = { context.startActivity(viewModel.shareBackupIntent()) }
                    )
                }
            }
        }
    }
}
