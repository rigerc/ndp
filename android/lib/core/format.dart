/// Formats a millisecond position as `m:ss` (or `h:mm:ss` from one hour).
String formatMs(int ms) {
  final total = (ms < 0 ? 0 : ms) ~/ 1000;
  final h = total ~/ 3600;
  final m = (total % 3600) ~/ 60;
  final s = total % 60;
  final ss = s.toString().padLeft(2, '0');
  if (h > 0) return '$h:${m.toString().padLeft(2, '0')}:$ss';
  return '$m:$ss';
}

/// The short fingerprint a person compares with the desktop screen:
/// the first eight hex digits, upper case, in groups of four (`AB12 CD34`).
String shortFingerprint(String fingerprintHex) {
  final hex = fingerprintHex.replaceAll(RegExp(r'[^0-9a-fA-F]'), '');
  final head = (hex.length < 8 ? hex : hex.substring(0, 8)).toUpperCase();
  if (head.length <= 4) return head;
  return '${head.substring(0, 4)} ${head.substring(4)}';
}
