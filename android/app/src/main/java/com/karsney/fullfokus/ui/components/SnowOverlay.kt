package com.karsney.fullfokus.ui.components

import androidx.compose.foundation.Canvas
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

private fun hash01(seed: Int): Float {
    var x = seed * 747796405 + 2891336453.toInt()
    val word = ((x ushr ((x ushr 28) + 4)) xor x) * 277803737
    x = (word ushr 22) xor word
    return (x.toUInt().toDouble() / UInt.MAX_VALUE.toDouble()).toFloat()
}

@Composable
fun SnowOverlay(modifier: Modifier = Modifier) {
    var timeSecs by remember { mutableFloatStateOf(0f) }

    LaunchedEffect(Unit) {
        var lastNanos = 0L
        while (true) {
            withFrameNanos { frameNanos ->
                if (lastNanos == 0L) {
                    lastNanos = frameNanos
                } else {
                    val deltaMs = (frameNanos - lastNanos) / 1_000_000L
                    if (deltaMs >= 32L) {
                        timeSecs = (timeSecs + deltaMs / 1000f) % 3600f
                        lastNanos = frameNanos
                    }
                }
            }
        }
    }

    val driftPath1 = remember { Path() }
    val driftPath2 = remember { Path() }
    val twoPi = (PI * 2.0).toFloat()

    Canvas(modifier = modifier) {
        val w = size.width
        val h = size.height
        val t = timeSecs
        val gust = 0.5f + 0.5f * sin(t * 0.24f)

        // Two subtle translucent snowdrift mounds along bottom edge
        val drifts = listOf(
            Triple(driftPath1, 24f * density, 0.08f),
            Triple(driftPath2, 13f * density, 0.13f)
        )
        drifts.forEachIndexed { idx, (path, baseH, alpha) ->
            val amp = if (idx == 0) 6f * density else 4f * density
            val freq = if (idx == 0) 1.35f else 2.1f
            val phase = if (idx == 0) 0.4f else 1.8f
            val steps = 32
            path.reset()
            path.moveTo(0f, h)
            for (s in 0..steps) {
                val u = s.toFloat() / steps.toFloat()
                val x = u * w
                val wave = sin(u * twoPi * freq + phase) * amp +
                    cos(u * twoPi * freq * 2.1f - phase * 0.7f) * (amp * 0.35f)
                path.lineTo(x, h - baseH + wave)
            }
            path.lineTo(w, h)
            path.close()
            drawPath(
                path = path,
                color = if (idx == 0) {
                    Color(0.86f, 0.93f, 1f, alpha)
                } else {
                    Color(0.95f, 0.98f, 1f, alpha)
                }
            )
        }

        // 56 deterministic snowflakes across 3 parallax layers with swirling gusts
        val flakeCount = 56
        for (i in 0 until flakeCount) {
            val layer = i % 3
            val r1 = hash01(i * 17 + 1)
            val r2 = hash01(i * 17 + 5)
            val r3 = hash01(i * 17 + 9)
            val r4 = hash01(i * 17 + 13)
            val r5 = hash01(i * 17 + 21)

            val speed = when (layer) {
                0 -> (16f + r2 * 10f) * density
                1 -> (28f + r2 * 16f) * density
                else -> (42f + r2 * 24f) * density
            }
            val radius = when (layer) {
                0 -> (1.1f + r5 * 0.8f) * density
                1 -> (1.8f + r5 * 1.1f) * density
                else -> (2.6f + r5 * 1.6f) * density
            }
            val alpha = when (layer) {
                0 -> 0.22f + r4 * 0.14f
                1 -> 0.36f + r4 * 0.18f
                else -> 0.54f + r4 * 0.20f
            }

            val ySpan = h + 40f * density
            val y = ((r3 * ySpan + t * speed) % ySpan) - 20f * density

            val windBase = (7f + layer * 4f) * density * (0.4f + 0.6f * gust)
            val sway = sin(t * (0.55f + r4 * 0.9f) + r5 * twoPi) * (10f + layer * 7f) * density
            val swirl = if (layer >= 1 && r5 > 0.45f) {
                cos(t * (1.8f + r4 * 1.4f) + r2 * twoPi) * (5f + layer * 4f) * density * (0.5f + 0.5f * gust)
            } else {
                0f
            }
            val xSpan = w + 60f * density
            var x = (r1 * xSpan + t * windBase + sway + swirl) % xSpan
            if (x < 0f) x += xSpan
            x -= 30f * density

            drawCircle(
                color = Color(0.92f, 0.96f, 1f, alpha),
                radius = radius,
                center = Offset(x, y)
            )

            // Delicate rotating 6-ray crystal glint on the largest near flakes
            if (layer == 2 && r5 > 0.72f) {
                val spin = t * (0.9f + r4 * 0.8f) + r1 * twoPi
                val rayLen = radius * 1.9f
                val glintColor = Color(0.84f, 0.94f, 1f, alpha * 0.58f)
                for (arm in 0 until 3) {
                    val ang = spin + arm * (twoPi / 6f)
                    val dx = cos(ang) * rayLen
                    val dy = sin(ang) * rayLen
                    drawLine(
                        color = glintColor,
                        start = Offset(x - dx, y - dy),
                        end = Offset(x + dx, y + dy),
                        strokeWidth = 0.9f * density
                    )
                }
            }
        }
    }
}
