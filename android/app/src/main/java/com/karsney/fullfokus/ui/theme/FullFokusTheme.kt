package com.karsney.fullfokus.ui.theme

import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import com.karsney.fullfokus.model.ThemeId

private val SubjectLight = listOf(
    Color(0xFFC45638),
    Color(0xFF2E6BB0),
    Color(0xFF337A5C),
    Color(0xFFC48423),
    Color(0xFF7B56A8),
    Color(0xFF23828A),
    Color(0xFFB84A6E),
    Color(0xFF646D7A)
)

private val SubjectDark = listOf(
    Color(0xFFE37B5C),
    Color(0xFF619BE0),
    Color(0xFF59B38C),
    Color(0xFFE3AB4D),
    Color(0xFFA882D6),
    Color(0xFF4EB3BC),
    Color(0xFFDE7497),
    Color(0xFF98A2B0)
)

const val SUBJECT_COUNT = 8

fun subjectColor(idx: Int, isDark: Boolean): Color {
    val safe = ((idx % SUBJECT_COUNT) + SUBJECT_COUNT) % SUBJECT_COUNT
    return if (isDark) SubjectDark[safe] else SubjectLight[safe]
}

fun themePreviewPair(themeId: ThemeId): Pair<Color, Color> = when (themeId) {
    ThemeId.LAV -> Color(0xFF232428) to Color(0xFFE03E36)
    ThemeId.KAGIT -> Color(0xFFF6F4EF) to Color(0xFFC44D29)
    ThemeId.KETEN -> Color(0xFFF1EFE8) to Color(0xFF3F6A52)
    ThemeId.BUZ -> Color(0xFFF3F5F8) to Color(0xFF2B5CE6)
    ThemeId.KOMUR -> Color(0xFF1C1D22) to Color(0xFFE37250)
    ThemeId.ORMAN -> Color(0xFF171F1C) to Color(0xFF5FA885)
    ThemeId.KAR -> Color(0xFF141B26) to Color(0xFF7CC4FA)
}

private fun colorSchemeFor(themeId: ThemeId): ColorScheme = when (themeId) {
    ThemeId.LAV -> darkColorScheme(
        primary = Color(0xFFE03E36),
        onPrimary = Color(0xFFF5F5F4),
        primaryContainer = Color(0xFF452423),
        onPrimaryContainer = Color(0xFFF8D6D4),
        secondary = Color(0xFFF5F5F4),
        onSecondary = Color(0xFF1E1F23),
        secondaryContainer = Color(0xFF383B42),
        onSecondaryContainer = Color(0xFFF5F5F4),
        background = Color(0xFF232428),
        onBackground = Color(0xFFF5F5F4),
        surface = Color(0xFF232428),
        onSurface = Color(0xFFF5F5F4),
        surfaceVariant = Color(0xFF383B42),
        onSurfaceVariant = Color(0xFFA8ABB4),
        surfaceContainerLowest = Color(0xFF1E1F23),
        surfaceContainerLow = Color(0xFF282A30),
        surfaceContainer = Color(0xFF2D2F35),
        surfaceContainerHigh = Color(0xFF353840),
        surfaceContainerHighest = Color(0xFF3F434D),
        outline = Color(0xFF4A4E59),
        outlineVariant = Color(0xFF343740),
        error = Color(0xFFEF6C65),
        onError = Color(0xFF1E1F23)
    )

    ThemeId.KAGIT -> lightColorScheme(
        primary = Color(0xFFC44D29),
        onPrimary = Color(0xFFFAF8F4),
        primaryContainer = Color(0xFFF5E2DB),
        onPrimaryContainer = Color(0xFF521B0A),
        secondary = Color(0xFF181715),
        onSecondary = Color(0xFFFAF8F4),
        secondaryContainer = Color(0xFFECE8DF),
        onSecondaryContainer = Color(0xFF181715),
        background = Color(0xFFF6F4EF),
        onBackground = Color(0xFF181715),
        surface = Color(0xFFF6F4EF),
        onSurface = Color(0xFF181715),
        surfaceVariant = Color(0xFFECE8DF),
        onSurfaceVariant = Color(0xFF66625B),
        surfaceContainerLowest = Color(0xFFFFFFFF),
        surfaceContainerLow = Color(0xFFFAF9F6),
        surfaceContainer = Color(0xFFFFFFFF),
        surfaceContainerHigh = Color(0xFFECE8DF),
        surfaceContainerHighest = Color(0xFFE1DCD1),
        outline = Color(0xFFCBC4B7),
        outlineVariant = Color(0xFFE3DDD2),
        error = Color(0xFFB3382E),
        onError = Color(0xFFFFFFFF)
    )

    ThemeId.KETEN -> lightColorScheme(
        primary = Color(0xFF3F6A52),
        onPrimary = Color(0xFFFAF9F5),
        primaryContainer = Color(0xFFDDE8E1),
        onPrimaryContainer = Color(0xFF173123),
        secondary = Color(0xFF1E1B18),
        onSecondary = Color(0xFFFAF9F5),
        secondaryContainer = Color(0xFFE5E0D5),
        onSecondaryContainer = Color(0xFF1E1B18),
        background = Color(0xFFF1EFE8),
        onBackground = Color(0xFF1E1B18),
        surface = Color(0xFFF1EFE8),
        onSurface = Color(0xFF1E1B18),
        surfaceVariant = Color(0xFFE5E0D5),
        onSurfaceVariant = Color(0xFF6B645C),
        surfaceContainerLowest = Color(0xFFFFFFFF),
        surfaceContainerLow = Color(0xFFF7F6F0),
        surfaceContainer = Color(0xFFFAF9F5),
        surfaceContainerHigh = Color(0xFFE5E0D5),
        surfaceContainerHighest = Color(0xFFD8D2C4),
        outline = Color(0xFFC7C0B3),
        outlineVariant = Color(0xFFDED9CE),
        error = Color(0xFFB3382E),
        onError = Color(0xFFFFFFFF)
    )

    ThemeId.BUZ -> lightColorScheme(
        primary = Color(0xFF2B5CE6),
        onPrimary = Color(0xFFFFFFFF),
        primaryContainer = Color(0xFFDEE7FC),
        onPrimaryContainer = Color(0xFF0E2569),
        secondary = Color(0xFF14181F),
        onSecondary = Color(0xFFFFFFFF),
        secondaryContainer = Color(0xFFE6EBF1),
        onSecondaryContainer = Color(0xFF14181F),
        background = Color(0xFFF3F5F8),
        onBackground = Color(0xFF14181F),
        surface = Color(0xFFF3F5F8),
        onSurface = Color(0xFF14181F),
        surfaceVariant = Color(0xFFE6EBF1),
        onSurfaceVariant = Color(0xFF5B6573),
        surfaceContainerLowest = Color(0xFFFFFFFF),
        surfaceContainerLow = Color(0xFFF9FAFC),
        surfaceContainer = Color(0xFFFFFFFF),
        surfaceContainerHigh = Color(0xFFE6EBF1),
        surfaceContainerHighest = Color(0xFFD9E1EA),
        outline = Color(0xFFC2CBD6),
        outlineVariant = Color(0xFFDDE3EB),
        error = Color(0xFFB3382E),
        onError = Color(0xFFFFFFFF)
    )

    ThemeId.KOMUR -> darkColorScheme(
        primary = Color(0xFFE37250),
        onPrimary = Color(0xFF1C1D22),
        primaryContainer = Color(0xFF422A22),
        onPrimaryContainer = Color(0xFFF8DDD4),
        secondary = Color(0xFFF2F2F0),
        onSecondary = Color(0xFF1C1D22),
        secondaryContainer = Color(0xFF2F313A),
        onSecondaryContainer = Color(0xFFF2F2F0),
        background = Color(0xFF1C1D22),
        onBackground = Color(0xFFF2F2F0),
        surface = Color(0xFF1C1D22),
        onSurface = Color(0xFFF2F2F0),
        surfaceVariant = Color(0xFF2F313A),
        onSurfaceVariant = Color(0xFF9FA1AB),
        surfaceContainerLowest = Color(0xFF17181C),
        surfaceContainerLow = Color(0xFF212329),
        surfaceContainer = Color(0xFF25272E),
        surfaceContainerHigh = Color(0xFF2F313A),
        surfaceContainerHighest = Color(0xFF393C47),
        outline = Color(0xFF484B57),
        outlineVariant = Color(0xFF2E3038),
        error = Color(0xFFEF6C65),
        onError = Color(0xFF1C1D22)
    )

    ThemeId.ORMAN -> darkColorScheme(
        primary = Color(0xFF5FA885),
        onPrimary = Color(0xFF171F1C),
        primaryContainer = Color(0xFF243D32),
        onPrimaryContainer = Color(0xFFD3ECDF),
        secondary = Color(0xFFEEF2EE),
        onSecondary = Color(0xFF171F1C),
        secondaryContainer = Color(0xFF293631),
        onSecondaryContainer = Color(0xFFEEF2EE),
        background = Color(0xFF171F1C),
        onBackground = Color(0xFFEEF2EE),
        surface = Color(0xFF171F1C),
        onSurface = Color(0xFFEEF2EE),
        surfaceVariant = Color(0xFF293631),
        onSurfaceVariant = Color(0xFF97A69E),
        surfaceContainerLowest = Color(0xFF121916),
        surfaceContainerLow = Color(0xFF1B2420),
        surfaceContainer = Color(0xFF202A26),
        surfaceContainerHigh = Color(0xFF293631),
        surfaceContainerHighest = Color(0xFF33433D),
        outline = Color(0xFF3F524A),
        outlineVariant = Color(0xFF26332D),
        error = Color(0xFFEF6C65),
        onError = Color(0xFF171F1C)
    )

    ThemeId.KAR -> darkColorScheme(
        primary = Color(0xFF7CC4FA),
        onPrimary = Color(0xFF0E1D2E),
        primaryContainer = Color(0xFF1E3349),
        onPrimaryContainer = Color(0xFFD4ECFF),
        secondary = Color(0xFFF2F6FA),
        onSecondary = Color(0xFF141B26),
        secondaryContainer = Color(0xFF253246),
        onSecondaryContainer = Color(0xFFF2F6FA),
        background = Color(0xFF141B26),
        onBackground = Color(0xFFF2F6FA),
        surface = Color(0xFF141B26),
        onSurface = Color(0xFFF2F6FA),
        surfaceVariant = Color(0xFF253246),
        onSurfaceVariant = Color(0xFF96A8BE),
        surfaceContainerLowest = Color(0xFF10161F),
        surfaceContainerLow = Color(0xFF18202D),
        surfaceContainer = Color(0xFF1C2534),
        surfaceContainerHigh = Color(0xFF253246),
        surfaceContainerHighest = Color(0xFF2F3F57),
        outline = Color(0xFF3D516E),
        outlineVariant = Color(0xFF243144),
        error = Color(0xFFEF6C65),
        onError = Color(0xFF141B26)
    )
}

@Composable
fun FullFokusTheme(
    themeId: ThemeId,
    content: @Composable () -> Unit
) {
    MaterialTheme(
        colorScheme = colorSchemeFor(themeId),
        content = content
    )
}
