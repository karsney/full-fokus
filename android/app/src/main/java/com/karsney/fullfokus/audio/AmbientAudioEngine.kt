package com.karsney.fullfokus.audio

import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack
import kotlin.math.PI
import kotlin.math.exp
import kotlin.math.sin
import kotlin.random.Random

class AmbientAudioEngine {
    @Volatile
    private var rainTarget = 0f

    @Volatile
    private var brownTarget = 0f

    @Volatile
    private var roomTarget = 0f

    @Volatile
    private var muted = false

    @Volatile
    private var playingAmbient = false

    @Volatile
    private var running = true

    private var ambientThread: Thread? = null

    fun setLevels(rain: Float, brown: Float, room: Float, isMuted: Boolean) {
        rainTarget = rain.coerceIn(0f, 1f)
        brownTarget = brown.coerceIn(0f, 1f)
        roomTarget = room.coerceIn(0f, 1f)
        muted = isMuted
        if (playingAmbient && hasAudibleLevel()) {
            ensureThreadStarted()
        }
    }

    fun setAmbientActive(active: Boolean) {
        playingAmbient = active
        if (active && hasAudibleLevel()) {
            ensureThreadStarted()
        }
    }

    fun playFocusDoneChime() {
        playToneSequence(
            notesHz = listOf(523.25, 659.25, 783.99, 1046.50),
            stepMs = 155,
            decay = 4.2,
            gain = 0.28f
        )
    }

    fun playBreakDoneChime() {
        playToneSequence(
            notesHz = listOf(783.99, 1046.50),
            stepMs = 165,
            decay = 5.0,
            gain = 0.26f
        )
    }

    fun release() {
        playingAmbient = false
        running = false
        ambientThread?.interrupt()
        ambientThread = null
    }

    private fun hasAudibleLevel(): Boolean =
        !muted && (rainTarget > 0.005f || brownTarget > 0.005f || roomTarget > 0.005f)

    @Synchronized
    private fun ensureThreadStarted() {
        if (ambientThread?.isAlive == true || !running) return
        ambientThread = Thread({ runAmbientLoop() }, "FullFokusAmbientAudio").apply {
            isDaemon = true
            start()
        }
    }

    private fun runAmbientLoop() {
        val sampleRate = 44100
        val minBuf = AudioTrack.getMinBufferSize(
            sampleRate,
            AudioFormat.CHANNEL_OUT_MONO,
            AudioFormat.ENCODING_PCM_16BIT
        ).coerceAtLeast(2048)

        val track = runCatching {
            AudioTrack.Builder()
                .setAudioAttributes(
                    AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_MEDIA)
                        .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                        .build()
                )
                .setAudioFormat(
                    AudioFormat.Builder()
                        .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                        .setSampleRate(sampleRate)
                        .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                        .build()
                )
                .setBufferSizeInBytes(minBuf * 2)
                .setTransferMode(AudioTrack.MODE_STREAM)
                .build()
        }.getOrNull() ?: return

        val chunk = ShortArray(1024)
        val rng = Random(System.nanoTime())
        var curRain = 0f
        var curBrown = 0f
        var curRoom = 0f
        var brownState = 0f
        var rainLp = 0f
        var roomState = 0f
        var silentChunks = 0

        try {
            track.play()
            while (running) {
                val active = playingAmbient && !muted
                val tRain = if (active) rainTarget else 0f
                val tBrown = if (active) brownTarget else 0f
                val tRoom = if (active) roomTarget else 0f

                var peak = 0f
                for (i in chunk.indices) {
                    curRain += (tRain - curRain) * 0.002f
                    curBrown += (tBrown - curBrown) * 0.002f
                    curRoom += (tRoom - curRoom) * 0.002f

                    val white = rng.nextFloat() * 2f - 1f
                    // Rain: softly filtered white noise with gentle modulation
                    rainLp += (white - rainLp) * 0.24f
                    val rainSample = (rainLp * 0.8f + white * 0.12f) * curRain * 0.42f

                    // Brown noise: integrated noise clamped cleanly
                    brownState = ((brownState + 0.02f * white) / 1.02f).coerceIn(-1f, 1f)
                    val brownSample = brownState * 2.4f * curBrown * 0.45f

                    // Room ambience: warm low rumble
                    roomState = ((roomState + 0.007f * white) / 1.007f).coerceIn(-1f, 1f)
                    val roomSample = roomState * 3.1f * curRoom * 0.36f

                    val mixed = (rainSample + brownSample + roomSample).coerceIn(-0.95f, 0.95f)
                    val abs = if (mixed < 0f) -mixed else mixed
                    if (abs > peak) peak = abs
                    chunk[i] = (mixed * Short.MAX_VALUE).toInt().toShort()
                }

                track.write(chunk, 0, chunk.size)

                if (!active && peak < 0.001f) {
                    silentChunks += 1
                    if (silentChunks > 12) break
                } else {
                    silentChunks = 0
                }
            }
        } catch (_: Throwable) {
            // Gracefully stop audio loop
        } finally {
            runCatching {
                track.stop()
                track.release()
            }
            ambientThread = null
        }
    }

    private fun playToneSequence(
        notesHz: List<Double>,
        stepMs: Int,
        decay: Double,
        gain: Float
    ) {
        Thread({
            val sampleRate = 44100
            val tailMs = 420
            val totalMs = notesHz.size * stepMs + tailMs
            val totalSamples = (sampleRate * totalMs) / 1000
            val pcm = ShortArray(totalSamples)

            notesHz.forEachIndexed { idx, freq ->
                val startSample = (sampleRate * idx * stepMs) / 1000
                val durationSamples = (sampleRate * (stepMs + tailMs)) / 1000
                for (i in 0 until durationSamples) {
                    val pos = startSample + i
                    if (pos >= totalSamples) break
                    val t = i.toDouble() / sampleRate.toDouble()
                    val attack = (i.toDouble() / (sampleRate * 0.008)).coerceAtMost(1.0)
                    val env = attack * exp(-decay * t)
                    val sample = (sin(2.0 * PI * freq * t) * 0.8 + sin(4.0 * PI * freq * t) * 0.2) * env * gain
                    val mixed = (pcm[pos] / Short.MAX_VALUE.toDouble() + sample).coerceIn(-0.98, 0.98)
                    pcm[pos] = (mixed * Short.MAX_VALUE).toInt().toShort()
                }
            }

            val track = runCatching {
                AudioTrack.Builder()
                    .setAudioAttributes(
                        AudioAttributes.Builder()
                            .setUsage(AudioAttributes.USAGE_NOTIFICATION)
                            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                            .build()
                    )
                    .setAudioFormat(
                        AudioFormat.Builder()
                            .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                            .setSampleRate(sampleRate)
                            .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                            .build()
                    )
                    .setBufferSizeInBytes(pcm.size * 2)
                    .setTransferMode(AudioTrack.MODE_STATIC)
                    .build()
            }.getOrNull() ?: return@Thread

            try {
                track.write(pcm, 0, pcm.size)
                track.play()
                Thread.sleep((totalMs + 120).toLong())
            } catch (_: Throwable) {
                // Ignore interrupted playback
            } finally {
                runCatching {
                    track.stop()
                    track.release()
                }
            }
        }, "FullFokusChime").apply {
            isDaemon = true
            start()
        }
    }
}
