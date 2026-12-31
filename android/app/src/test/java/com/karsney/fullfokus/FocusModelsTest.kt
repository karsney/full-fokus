package com.karsney.fullfokus

import com.karsney.fullfokus.model.SessionEntry
import com.karsney.fullfokus.model.computeFlowBreakMin
import com.karsney.fullfokus.model.computeStreaks
import com.karsney.fullfokus.model.formatMmSs
import org.junit.Assert.assertEquals
import org.junit.Test
import java.time.LocalDate

class FocusModelsTest {
    @Test
    fun flowBreakPreservesConfiguredBaseForShortOverrun() {
        assertEquals(5, computeFlowBreakMin(5, 0L, 45))
        assertEquals(5, computeFlowBreakMin(5, 4L, 45))
        assertEquals(10, computeFlowBreakMin(10, 299L, 45))
    }

    @Test
    fun flowBreakAddsOneMinutePerFiveExtraMinutes() {
        assertEquals(6, computeFlowBreakMin(5, 300L, 45))
        assertEquals(12, computeFlowBreakMin(10, 600L, 45))
        assertEquals(18, computeFlowBreakMin(15, 900L, 60))
    }

    @Test
    fun flowBreakRespectsCapAndNegativeGuard() {
        assertEquals(5, computeFlowBreakMin(5, -30L, 45))
        assertEquals(45, computeFlowBreakMin(10, 30_000L, 45))
        assertEquals(50, computeFlowBreakMin(50, 600L, 45))
    }

    @Test
    fun formatMmSsFormatsCleanly() {
        assertEquals("00:00", formatMmSs(0L))
        assertEquals("00:00", formatMmSs(-5L))
        assertEquals("25:00", formatMmSs(1500L))
        assertEquals("04:09", formatMmSs(249L))
    }

    @Test
    fun streaksHandleCurrentAndBestRuns() {
        val today = LocalDate.of(2026, 12, 31)
        val sessions = listOf(
            SessionEntry(1, "2026-12-20", "10:00", 10, 25, "A"),
            SessionEntry(2, "2026-12-21", "10:00", 10, 25, "A"),
            SessionEntry(3, "2026-12-22", "10:00", 10, 25, "A"),
            SessionEntry(4, "2026-12-23", "10:00", 10, 25, "A"),
            SessionEntry(5, "2026-12-29", "10:00", 10, 25, "B"),
            SessionEntry(6, "2026-12-30", "10:00", 10, 25, "B"),
            SessionEntry(7, "2026-12-31", "10:00", 10, 25, "B")
        )
        assertEquals(3 to 4, computeStreaks(sessions, today))
    }
}
