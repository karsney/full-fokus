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
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.karsney.fullfokus.i18n.AppStrings
import com.karsney.fullfokus.model.AppLang
import com.karsney.fullfokus.model.AppSettings
import com.karsney.fullfokus.model.AppState
import com.karsney.fullfokus.model.ThemeId
import com.karsney.fullfokus.ui.theme.themePreviewPair

@Composable
fun SettingsScreen(
    state: AppState,
    strings: AppStrings,
    hasDndAccess: () -> Boolean,
    onOpenDndSettings: () -> Unit,
    onSetLanguage: (AppLang) -> Unit,
    onSetTheme: (ThemeId) -> Unit,
    onUpdateSettings: ((AppSettings) -> AppSettings) -> Unit,
    onTestChime: () -> Unit,
    onShareBackup: () -> Unit
) {
    val cs = MaterialTheme.colorScheme
    val st = state.settings

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp, vertical = 16.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp)
    ) {
        Text(strings.navSettings, style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.SemiBold)

        Surface(
            shape = RoundedCornerShape(18.dp),
            color = cs.surfaceContainer,
            modifier = Modifier.fillMaxWidth()
        ) {
            Row(
                modifier = Modifier.padding(16.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Text(strings.settingsLanguage, style = MaterialTheme.typography.titleMedium)
                SingleChoiceSegmentedButtonRow {
                    val langs = listOf(AppLang.TR to "TR", AppLang.EN to "EN")
                    langs.forEachIndexed { idx, (lang, label) ->
                        SegmentedButton(
                            selected = st.lang == lang,
                            onClick = { onSetLanguage(lang) },
                            shape = SegmentedButtonDefaults.itemShape(index = idx, count = langs.size),
                            label = { Text(label) }
                        )
                    }
                }
            }
        }

        Surface(
            shape = RoundedCornerShape(18.dp),
            color = cs.surfaceContainer,
            modifier = Modifier.fillMaxWidth()
        ) {
            Column(
                modifier = Modifier.padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                Text(strings.settingsTheme, style = MaterialTheme.typography.titleMedium)
                val baseThemes = ThemeId.entries.filter { it != ThemeId.KAR }.chunked(3)
                baseThemes.forEach { rowItems ->
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        rowItems.forEach { themeId ->
                            val (bgSwatch, accentSwatch) = themePreviewPair(themeId)
                            val selected = themeId == st.theme
                            Surface(
                                shape = RoundedCornerShape(14.dp),
                                color = if (selected) cs.primaryContainer else cs.surfaceContainerHigh,
                                modifier = Modifier
                                    .weight(1f)
                                    .then(
                                        if (selected) Modifier.border(1.5.dp, cs.primary, RoundedCornerShape(14.dp))
                                        else Modifier
                                    )
                                    .clickable { onSetTheme(themeId) }
                            ) {
                                Column(
                                    modifier = Modifier.padding(vertical = 12.dp, horizontal = 8.dp),
                                    horizontalAlignment = Alignment.CenterHorizontally,
                                    verticalArrangement = Arrangement.spacedBy(8.dp)
                                ) {
                                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                        Box(
                                            modifier = Modifier
                                                .size(16.dp)
                                                .clip(CircleShape)
                                                .background(bgSwatch)
                                                .border(1.dp, cs.outlineVariant, CircleShape)
                                        )
                                        Box(
                                            modifier = Modifier
                                                .size(16.dp)
                                                .clip(CircleShape)
                                                .background(accentSwatch)
                                        )
                                    }
                                    Text(strings.themeName(themeId), style = MaterialTheme.typography.labelLarge)
                                }
                            }
                        }
                    }
                }

                val (snowBg, snowAccent) = themePreviewPair(ThemeId.KAR)
                val snowSelected = st.theme == ThemeId.KAR
                Surface(
                    shape = RoundedCornerShape(14.dp),
                    color = if (snowSelected) cs.primaryContainer else cs.surfaceContainerHigh,
                    modifier = Modifier
                        .fillMaxWidth()
                        .then(
                            if (snowSelected) Modifier.border(1.5.dp, cs.primary, RoundedCornerShape(14.dp))
                            else Modifier
                        )
                        .clickable { onSetTheme(ThemeId.KAR) }
                ) {
                    Row(
                        modifier = Modifier.padding(vertical = 12.dp, horizontal = 14.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        Box(
                            modifier = Modifier
                                .size(16.dp)
                                .clip(CircleShape)
                                .background(snowBg)
                                .border(1.dp, cs.outlineVariant, CircleShape)
                        )
                        Box(
                            modifier = Modifier
                                .size(16.dp)
                                .clip(CircleShape)
                                .background(snowAccent)
                        )
                        Text(
                            strings.themeName(ThemeId.KAR),
                            style = MaterialTheme.typography.labelLarge,
                            modifier = Modifier.weight(1f)
                        )
                        Text(
                            strings.animatedTag,
                            style = MaterialTheme.typography.bodySmall,
                            color = cs.onSurfaceVariant
                        )
                    }
                }
            }
        }

        Surface(
            shape = RoundedCornerShape(18.dp),
            color = cs.surfaceContainer,
            modifier = Modifier.fillMaxWidth()
        ) {
            Column(
                modifier = Modifier.padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                Text(strings.settingsDurations, style = MaterialTheme.typography.titleMedium)
                StepperRow(strings.focusDuration, "${st.focusMin} ${strings.minUnit}",
                    onMinus = { onUpdateSettings { it.copy(focusMin = (it.focusMin - 5).coerceAtLeast(5)) } },
                    onPlus = { onUpdateSettings { it.copy(focusMin = (it.focusMin + 5).coerceAtMost(120)) } }
                )
                StepperRow(strings.shortBreakDuration, "${st.shortBreakMin} ${strings.minUnit}",
                    onMinus = { onUpdateSettings { it.copy(shortBreakMin = (it.shortBreakMin - 1).coerceAtLeast(1)) } },
                    onPlus = { onUpdateSettings { it.copy(shortBreakMin = (it.shortBreakMin + 1).coerceAtMost(30)) } }
                )
                StepperRow(strings.longBreakDuration, "${st.longBreakMin} ${strings.minUnit}",
                    onMinus = { onUpdateSettings { it.copy(longBreakMin = (it.longBreakMin - 5).coerceAtLeast(5)) } },
                    onPlus = { onUpdateSettings { it.copy(longBreakMin = (it.longBreakMin + 5).coerceAtMost(60)) } }
                )
                StepperRow(strings.longBreakInterval, "${st.longBreakInterval}",
                    onMinus = { onUpdateSettings { it.copy(longBreakInterval = (it.longBreakInterval - 1).coerceAtLeast(2)) } },
                    onPlus = { onUpdateSettings { it.copy(longBreakInterval = (it.longBreakInterval + 1).coerceAtMost(8)) } }
                )
            }
        }

        Surface(
            shape = RoundedCornerShape(18.dp),
            color = cs.surfaceContainer,
            modifier = Modifier.fillMaxWidth()
        ) {
            Column(
                modifier = Modifier.padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                Text(strings.settingsBehavior, style = MaterialTheme.typography.titleMedium)

                ToggleRow(
                    title = strings.flowModeLabel,
                    description = strings.flowModeDesc,
                    checked = st.flowMode,
                    onCheckedChange = { v -> onUpdateSettings { it.copy(flowMode = v) } }
                )

                ToggleRow(
                    title = strings.autoStartLabel,
                    description = null,
                    checked = st.autoStart,
                    onCheckedChange = { v -> onUpdateSettings { it.copy(autoStart = v) } }
                )

                ToggleRow(
                    title = strings.autoDndLabel,
                    description = strings.autoDndDesc,
                    checked = st.autoDnd,
                    onCheckedChange = { v ->
                        if (v && !hasDndAccess()) {
                            onOpenDndSettings()
                        } else {
                            onUpdateSettings { it.copy(autoDnd = v) }
                        }
                    }
                )

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Text(strings.chimeLabel, style = MaterialTheme.typography.bodyLarge, modifier = Modifier.weight(1f))
                    TextButton(onClick = onTestChime) {
                        Text(strings.testChime)
                    }
                    Switch(
                        checked = st.chimeEnabled,
                        onCheckedChange = { v -> onUpdateSettings { it.copy(chimeEnabled = v) } }
                    )
                }
            }
        }

        FilledTonalButton(
            onClick = onShareBackup,
            modifier = Modifier
                .fillMaxWidth()
                .height(50.dp),
            shape = RoundedCornerShape(14.dp)
        ) {
            Text(strings.exportBackup)
        }

        Spacer(modifier = Modifier.height(6.dp))
    }
}

@Composable
private fun StepperRow(
    label: String,
    value: String,
    onMinus: () -> Unit,
    onPlus: () -> Unit
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        Text(label, style = MaterialTheme.typography.bodyLarge, modifier = Modifier.weight(1f))
        Row(verticalAlignment = Alignment.CenterVertically) {
            TextButton(onClick = onMinus) { Text("-") }
            Text(value, style = MaterialTheme.typography.bodyMedium, fontWeight = FontWeight.Medium)
            TextButton(onClick = onPlus) { Text("+") }
        }
    }
}

@Composable
private fun ToggleRow(
    title: String,
    description: String?,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        Column(modifier = Modifier.weight(1f)) {
            Text(title, style = MaterialTheme.typography.bodyLarge)
            if (description != null) {
                Text(
                    description,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
        }
        Switch(checked = checked, onCheckedChange = onCheckedChange)
    }
}
