import 'package:flutter/material.dart';

/// Segue brand tokens (`docs/mockups-v2/assets/segue/tokens.css`).
abstract final class SegueColors {
  static const violet = Color(0xFF8B5CF6);
  static const midnight = Color(0xFF0B0F2B);
  static const surface = Color(0xFF171A35);
  static const surfaceRaised = Color(0xFF222543);
  static const white = Color(0xFFFAFAFF);
  static const darkMuted = Color(0xFFCBD5E1);
  static const ink = Color(0xFF111124);
  static const actionDark = Color(0xFFB9A5FF);
  static const line = Color(0xFF363A60);
  static const controlLine = Color(0xFF74789D);
  static const subtle = Color(0xFFAAB0CD);
  static const green = Color(0xFFA3C79B);
  static const amber = Color(0xFFE5C07B);
  static const error = Color(0xFFFF9AA8);
}

ThemeData buildTheme() {
  const scheme = ColorScheme(
    brightness: Brightness.dark,
    primary: SegueColors.actionDark,
    onPrimary: SegueColors.ink,
    primaryContainer: Color(0xFF2B2358),
    onPrimaryContainer: SegueColors.white,
    secondary: SegueColors.violet,
    onSecondary: SegueColors.white,
    error: SegueColors.error,
    onError: SegueColors.ink,
    surface: SegueColors.midnight,
    onSurface: SegueColors.white,
    onSurfaceVariant: SegueColors.darkMuted,
    outline: SegueColors.controlLine,
    outlineVariant: SegueColors.line,
    surfaceContainerLowest: SegueColors.midnight,
    surfaceContainerLow: SegueColors.surface,
    surfaceContainer: SegueColors.surface,
    surfaceContainerHigh: SegueColors.surfaceRaised,
    surfaceContainerHighest: SegueColors.surfaceRaised,
  );
  final base = ThemeData(
    colorScheme: scheme,
    useMaterial3: true,
    fontFamily: 'Inter',
    scaffoldBackgroundColor: SegueColors.midnight,
  );
  return base.copyWith(
    appBarTheme: const AppBarTheme(
      backgroundColor: SegueColors.midnight,
      surfaceTintColor: Colors.transparent,
      elevation: 0,
      scrolledUnderElevation: 0,
    ),
    dividerTheme: const DividerThemeData(color: SegueColors.line, space: 1),
    navigationBarTheme: NavigationBarThemeData(
      backgroundColor: SegueColors.surface,
      indicatorColor: Colors.transparent,
      height: 62,
      labelTextStyle: WidgetStateProperty.resolveWith(
        (states) => TextStyle(
          fontSize: 11,
          fontWeight: FontWeight.w500,
          color: states.contains(WidgetState.selected)
              ? SegueColors.actionDark
              : SegueColors.darkMuted,
        ),
      ),
      iconTheme: WidgetStateProperty.resolveWith(
        (states) => IconThemeData(
          color: states.contains(WidgetState.selected)
              ? SegueColors.actionDark
              : SegueColors.darkMuted,
        ),
      ),
    ),
    sliderTheme: base.sliderTheme.copyWith(
      trackHeight: 3,
      activeTrackColor: SegueColors.actionDark,
      inactiveTrackColor: SegueColors.line,
      thumbColor: SegueColors.actionDark,
      overlayColor: SegueColors.actionDark.withAlpha(40),
    ),
    inputDecorationTheme: InputDecorationTheme(
      filled: true,
      fillColor: SegueColors.surface,
      contentPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 12),
      border: OutlineInputBorder(
        borderRadius: BorderRadius.circular(8),
        borderSide: const BorderSide(color: SegueColors.controlLine),
      ),
      enabledBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(8),
        borderSide: const BorderSide(color: SegueColors.controlLine),
      ),
      focusedBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(8),
        borderSide: const BorderSide(color: SegueColors.actionDark),
      ),
    ),
    filledButtonTheme: FilledButtonThemeData(
      style: FilledButton.styleFrom(
        minimumSize: const Size(64, 44),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
        backgroundColor: SegueColors.actionDark,
        foregroundColor: SegueColors.ink,
        textStyle: const TextStyle(fontWeight: FontWeight.w600),
      ),
    ),
    outlinedButtonTheme: OutlinedButtonThemeData(
      style: OutlinedButton.styleFrom(
        minimumSize: const Size(64, 44),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
        side: const BorderSide(color: SegueColors.controlLine),
        foregroundColor: SegueColors.white,
      ),
    ),
    textButtonTheme: TextButtonThemeData(
      style: TextButton.styleFrom(
        minimumSize: const Size(44, 44),
        foregroundColor: SegueColors.actionDark,
      ),
    ),
  );
}
