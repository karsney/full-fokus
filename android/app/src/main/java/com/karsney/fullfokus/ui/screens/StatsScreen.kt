package com.karsney.fullfokus.ui.screens

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.ChevronLeft
import androidx.compose.material.icons.outlined.ChevronRight
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.karsney.fullfokus.i18n.AppStrings
import com.karsney.fullfokus.model.AppState
import com.karsney.fullfokus.model.SessionEntry
import com.karsney.fullfokus.model.StatsPeriod
import com.karsney.fullfokus.ui.components.FullFokusConfirmDialog
import com.karsney.fullfokus.model.computeStreaks
import com.karsney.fullfokus.model.formatDurationCompact
import com.karsney.fullfokus.ui.theme.subjectColor
import java.time.DayOfWeek
import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.time.temporal.TemporalAdjusters

private data class ChartBarBucket(
    val label: String,
    val segments: List<Pair<Color, Int>>
) {
    val total: Int get() = segments.sumOf { it.second }
}

@Composable
fun StatsScreen(
    state: AppState,
    strings: AppStrings,
    onDeleteSession: (Long) -> Unit
) {
    val cs = MaterialTheme.colorScheme
    val isDark = state.settings.theme.isDark

    var period by remember { mutableStateOf(StatsPeriod.WEEK) }
    var anchor by remember { mutableStateOf(LocalDate.now()) }
    var pendingDeleteSession by remember { mutableStateOf<SessionEntry?>(null) }

    val (start, end) = when (period) {
        StatsPeriod.DAY -> anchor to anchor
        StatsPeriod.WEEK -> {
            val s = anchor.with(TemporalAdjusters.previousOrSame(DayOfWeek.MONDAY))
            s to s.plusDays(6)
        }
        StatsPeriod.MONTH -> {
            val s = anchor.withDayOfMonth(1)
            s to s.withDayOfMonth(s.lengthOfMonth())
        }
        StatsPeriod.YEAR -> {
            LocalDate.of(anchor.year, 1, 1) to LocalDate.of(anchor.year, 12, 31)
        }
    }

    val startKey = start.toString()
    val endKey = end.toString()
    val periodSessions = state.sessions.filter { it.date in startKey..endKey }
    val totalMins = periodSessions.sumOf { it.minutes }
    val activeDays = periodSessions.map { it.date }.toSet().size.coerceAtLeast(1)
    val avgMins = if (totalMins == 0) 0 else totalMins / activeDays

    val bySubject = periodSessions
        .groupBy { it.subject.ifBlank { strings.unnamed } }
        .map { (subj, list) ->
            Triple(subj, list.sumOf { it.minutes }, list.first().colorIdx)
        }
        .sortedByDescending { it.second }

    val (currentStreak, bestStreak) = computeStreaks(state.sessions)

    val dateLabel = when (period) {
        StatsPeriod.DAY -> anchor.format(DateTimeFormatter.ofPattern("d MMM"))
        StatsPeriod.WEEK -> "${start.format(DateTimeFormatter.ofPattern("d MMM"))}  ${end.format(DateTimeFormatter.ofPattern("d MMM"))}"
        StatsPeriod.MONTH -> anchor.format(DateTimeFormatter.ofPattern("MMM yyyy"))
        StatsPeriod.YEAR -> anchor.year.toString()
    }

    val buckets: List<ChartBarBucket> = when (period) {
        StatsPeriod.DAY -> (0..23 step 3).map { hStart ->
            val segs = periodSessions
                .filter { it.hour in hStart..(hStart + 2) }
                .groupBy { it.subject }
                .map { (_, list) -> subjectColor(list.first().colorIdx, isDark) to list.sumOf { it.minutes } }
            ChartBarBucket(String.format("%02d", hStart), segs)
        }
        StatsPeriod.WEEK -> (0..6).map { i ->
            val d = start.plusDays(i.toLong()).toString()
            val segs = periodSessions
                .filter { it.date == d }
                .groupBy { it.subject }
                .map { (_, list) -> subjectColor(list.first().colorIdx, isDark) to list.sumOf { it.minutes } }
                .sortedByDescending { it.second }
            ChartBarBucket(strings.weekdaysShort[i], segs)
        }
        StatsPeriod.MONTH -> {
            val chunks = listOf(1..7, 8..14, 15..21, 22..start.lengthOfMonth())
            chunks.mapIndexed { idx, range ->
                val segs = periodSessions
                    .filter {
                        val dom = runCatching { LocalDate.parse(it.date).dayOfMonth }.getOrDefault(0)
                        dom in range
                    }
                    .groupBy { it.subject }
                    .map { (_, list) -> subjectColor(list.first().colorIdx, isDark) to list.sumOf { it.minutes } }
                ChartBarBucket("W${idx + 1}", segs)
            }
        }
        StatsPeriod.YEAR -> (1..12).map { m ->
            val prefix = String.format("%04d-%02d", anchor.year, m)
            val segs = periodSessions
                .filter { it.date.startsWith(prefix) }
                .groupBy { it.subject }
                .map { (_, list) -> subjectColor(list.first().colorIdx, isDark) to list.sumOf { it.minutes } }
            ChartBarBucket(m.toString(), segs)
        }
    }

    val maxBucket = (buckets.maxOfOrNull { it.total } ?: 0).coerceAtLeast(60)
    val niceMax = ((maxBucket + 59) / 60) * 60

    LazyColumn(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 20.dp, vertical = 16.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp)
    ) {
        item {
        SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth()) {
            val periods = listOf(
                StatsPeriod.DAY to strings.periodDay,
                StatsPeriod.WEEK to strings.periodWeek,
                StatsPeriod.MONTH to strings.periodMonth,
                StatsPeriod.YEAR to strings.periodYear
            )
            periods.forEachIndexed { idx, (p, label) ->
                SegmentedButton(
                    selected = period == p,
                    onClick = { period = p },
                    shape = SegmentedButtonDefaults.itemShape(index = idx, count = periods.size),
                    label = { Text(label, maxLines = 1) }
                )
            }
        }
        }

        item {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            IconButton(onClick = {
                anchor = when (period) {
                    StatsPeriod.DAY -> anchor.minusDays(1)
                    StatsPeriod.WEEK -> anchor.minusWeeks(1)
                    StatsPeriod.MONTH -> anchor.minusMonths(1)
                    StatsPeriod.YEAR -> anchor.minusYears(1)
                }
            }) {
                Icon(Icons.Outlined.ChevronLeft, contentDescription = null)
            }
            Text(dateLabel, style = MaterialTheme.typography.titleMedium)
            IconButton(onClick = {
                anchor = when (period) {
                    StatsPeriod.DAY -> anchor.plusDays(1)
                    StatsPeriod.WEEK -> anchor.plusWeeks(1)
                    StatsPeriod.MONTH -> anchor.plusMonths(1)
                    StatsPeriod.YEAR -> anchor.plusYears(1)
                }
            }) {
                Icon(Icons.Outlined.ChevronRight, contentDescription = null)
            }
        }
        }

        item {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            KpiCard(
                label = strings.kpiTotal,
                value = formatDurationCompact(totalMins, strings.hoursShort, strings.minUnit),
                modifier = Modifier.weight(1f)
            )
            KpiCard(
                label = strings.kpiSessions,
                value = periodSessions.size.toString(),
                modifier = Modifier.weight(1f)
            )
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            KpiCard(
                label = strings.kpiAvg,
                value = formatDurationCompact(avgMins, strings.hoursShort, strings.minUnit),
                modifier = Modifier.weight(1f)
            )
            KpiCard(
                label = strings.kpiTop,
                value = bySubject.firstOrNull()?.first ?: strings.unnamed,
                modifier = Modifier.weight(1f)
            )
        }
        }
        }

        item {
        Surface(
            shape = RoundedCornerShape(18.dp),
            color = cs.surfaceContainer,
            modifier = Modifier.fillMaxWidth()
        ) {
            Column(modifier = Modifier.padding(16.dp)) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(170.dp)
                ) {
                    Column(
                        modifier = Modifier
                            .width(56.dp)
                            .padding(end = 8.dp, bottom = 22.dp)
                            .height(148.dp),
                        verticalArrangement = Arrangement.SpaceBetween,
                        horizontalAlignment = Alignment.End
                    ) {
                        Text(
                            formatDurationCompact(niceMax, strings.hoursShort, strings.minUnit),
                            fontSize = 10.sp,
                            maxLines = 1,
                            color = cs.onSurfaceVariant
                        )
                        Text(
                            formatDurationCompact(niceMax / 2, strings.hoursShort, strings.minUnit),
                            fontSize = 10.sp,
                            maxLines = 1,
                            color = cs.onSurfaceVariant
                        )
                        Text("0", fontSize = 10.sp, color = cs.onSurfaceVariant)
                    }

                    Canvas(
                        modifier = Modifier
                            .weight(1f)
                            .height(148.dp)
                    ) {
                        val slotW = size.width / buckets.size.coerceAtLeast(1)
                        val barW = (slotW * 0.56f).coerceIn(8.dp.toPx(), 26.dp.toPx())
                        val h = size.height

                        listOf(0f, 0.5f).forEach { frac ->
                            val y = h * frac
                            drawLine(
                                color = cs.outlineVariant,
                                start = Offset(0f, y),
                                end = Offset(size.width, y),
                                strokeWidth = 1.dp.toPx()
                            )
                        }

                        buckets.forEachIndexed { idx, bucket ->
                            val x = idx * slotW + (slotW - barW) / 2f
                            drawRoundRect(
                                color = cs.surfaceContainerHighest,
                                topLeft = Offset(x, 0f),
                                size = Size(barW, h),
                                cornerRadius = CornerRadius(6.dp.toPx())
                            )
                            var curBottom = h
                            bucket.segments.forEach { (color, mins) ->
                                val segH = (mins.toFloat() / niceMax) * h
                                if (segH >= 2f) {
                                    drawRoundRect(
                                        color = color,
                                        topLeft = Offset(x, (curBottom - segH).coerceAtLeast(0f)),
                                        size = Size(barW, segH.coerceAtMost(curBottom)),
                                        cornerRadius = CornerRadius(4.dp.toPx())
                                    )
                                    curBottom -= segH + 1.5.dp.toPx()
                                }
                            }
                        }
                    }
                }

                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(start = 56.dp)
                ) {
                    buckets.forEach { b ->
                        Text(
                            text = b.label,
                            fontSize = 10.sp,
                            color = cs.onSurfaceVariant,
                            textAlign = TextAlign.Center,
                            maxLines = 1,
                            modifier = Modifier.weight(1f)
                        )
                    }
                }
            }
        }
        }

        if (bySubject.isEmpty()) {
            item {
                Text(
                    strings.noStats,
                    style = MaterialTheme.typography.bodyMedium,
                    color = cs.onSurfaceVariant,
                    modifier = Modifier.padding(vertical = 8.dp)
                )
            }
        } else {
            item {
                Text(strings.bySubject, style = MaterialTheme.typography.titleMedium)
            }
            val totalSafe = totalMins.coerceAtLeast(1)
            items(bySubject, key = { it.first }) { (subj, mins, colorIdx) ->
                val color = subjectColor(colorIdx, isDark)
                val pct = (mins * 100) / totalSafe
                Surface(
                    shape = RoundedCornerShape(14.dp),
                    color = cs.surfaceContainer,
                    modifier = Modifier.fillMaxWidth()
                ) {
                    Column(
                        modifier = Modifier.padding(horizontal = 16.dp, vertical = 12.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                            Box(
                                modifier = Modifier
                                    .size(9.dp)
                                    .clip(CircleShape)
                                    .background(color)
                            )
                            Text(
                                subj,
                                style = MaterialTheme.typography.bodyMedium,
                                modifier = Modifier.weight(1f),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                            Text("$pct%", style = MaterialTheme.typography.bodySmall, color = cs.onSurfaceVariant)
                            Text(
                                formatDurationCompact(mins, strings.hoursShort, strings.minUnit),
                                style = MaterialTheme.typography.bodyMedium,
                                fontWeight = FontWeight.Medium
                            )
                        }
                        LinearProgressIndicator(
                            progress = { (mins.toFloat() / totalSafe).coerceIn(0f, 1f) },
                            color = color,
                            trackColor = cs.surfaceContainerHighest,
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(5.dp)
                                .clip(RoundedCornerShape(5.dp))
                        )
                    }
                }
            }
        }

        if (periodSessions.isNotEmpty()) {
            item {
                Text(strings.recordsTitle, style = MaterialTheme.typography.titleMedium)
            }
            items(periodSessions.take(50), key = { "rec_${it.id}" }) { entry ->
                val color = subjectColor(entry.colorIdx, isDark)
                val timeTag = if (period == StatsPeriod.DAY) {
                    entry.finishedAt
                } else {
                    val shortDate = if (entry.date.length >= 10) entry.date.substring(5, 10) else entry.date
                    "$shortDate ${entry.finishedAt}"
                }
                Surface(
                    shape = RoundedCornerShape(14.dp),
                    color = cs.surfaceContainer,
                    modifier = Modifier.fillMaxWidth()
                ) {
                    Row(
                        modifier = Modifier.padding(start = 14.dp, end = 4.dp, top = 6.dp, bottom = 6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        Box(
                            modifier = Modifier
                                .size(8.dp)
                                .clip(CircleShape)
                                .background(color)
                        )
                        Text(
                            timeTag,
                            style = MaterialTheme.typography.bodySmall,
                            color = cs.onSurfaceVariant
                        )
                        Text(
                            entry.subject.ifBlank { strings.unnamed },
                            style = MaterialTheme.typography.bodyMedium,
                            modifier = Modifier.weight(1f),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                        Text(
                            formatDurationCompact(entry.minutes, strings.hoursShort, strings.minUnit),
                            style = MaterialTheme.typography.bodySmall,
                            color = cs.onSurfaceVariant
                        )
                        IconButton(onClick = { pendingDeleteSession = entry }) {
                            Icon(Icons.Outlined.Close, contentDescription = null)
                        }
                    }
                }
            }
        }

        item {
        Surface(
            shape = RoundedCornerShape(18.dp),
            color = cs.surfaceContainer,
            modifier = Modifier.fillMaxWidth()
        ) {
            Column(
                modifier = Modifier.padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(strings.heatmapTitle, style = MaterialTheme.typography.titleMedium)
                    Text(
                        "${strings.currentStreak}: $currentStreak ${strings.daysUnit}",
                        style = MaterialTheme.typography.bodySmall,
                        color = cs.onSurfaceVariant
                    )
                }

                val today = LocalDate.now()
                val minutesByDate = state.sessions
                    .groupBy { it.date }
                    .mapValues { (_, list) -> list.sumOf { it.minutes } }
                val weeks = 16
                val startHeat = today.minusWeeks((weeks - 1).toLong())
                    .with(TemporalAdjusters.previousOrSame(DayOfWeek.MONDAY))

                Canvas(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(104.dp)
                ) {
                    val gap = 4.dp.toPx()
                    val cellW = (size.width - gap * (weeks - 1)) / weeks
                    val cellH = (size.height - gap * 6) / 7
                    val cell = minOf(cellW, cellH)
                    val offsetX = (size.width - (cell * weeks + gap * (weeks - 1))) / 2f

                    for (w in 0 until weeks) {
                        for (d in 0 until 7) {
                            val date = startHeat.plusDays((w * 7 + d).toLong())
                            val mins = minutesByDate[date.toString()] ?: 0
                            val color = when {
                                mins <= 0 -> cs.surfaceContainerHighest
                                mins < 30 -> cs.primary.copy(alpha = 0.28f)
                                mins < 60 -> cs.primary.copy(alpha = 0.52f)
                                mins < 120 -> cs.primary.copy(alpha = 0.76f)
                                else -> cs.primary
                            }
                            drawRoundRect(
                                color = color,
                                topLeft = Offset(offsetX + w * (cell + gap), d * (cell + gap)),
                                size = Size(cell, cell),
                                cornerRadius = CornerRadius(3.dp.toPx())
                            )
                        }
                    }
                }

                Spacer(modifier = Modifier.height(2.dp))
                Text(
                    "${strings.bestStreak}: $bestStreak ${strings.daysUnit}",
                    style = MaterialTheme.typography.bodySmall,
                    color = cs.onSurfaceVariant
                )
            }
        }
        }
    }

    pendingDeleteSession?.let { entry ->
        val subject = entry.subject.ifBlank { strings.unnamed }
        FullFokusConfirmDialog(
            title = strings.deleteSessionTitle,
            body = "$subject (${entry.finishedAt}, ${formatDurationCompact(entry.minutes, strings.hoursShort, strings.minUnit)})\n${strings.deleteSessionBody}",
            confirmLabel = strings.deleteAction,
            cancelLabel = strings.cancel,
            isDanger = true,
            onConfirm = {
                pendingDeleteSession = null
                onDeleteSession(entry.id)
            },
            onDismiss = { pendingDeleteSession = null }
        )
    }
}

@Composable
private fun KpiCard(
    label: String,
    value: String,
    modifier: Modifier = Modifier
) {
    Surface(
        shape = RoundedCornerShape(16.dp),
        color = MaterialTheme.colorScheme.surfaceContainer,
        modifier = modifier
    ) {
        Column(modifier = Modifier.padding(14.dp)) {
            Text(
                label,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
            Spacer(modifier = Modifier.height(4.dp))
            Text(
                value,
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
    }
}
