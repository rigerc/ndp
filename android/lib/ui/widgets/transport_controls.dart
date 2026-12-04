import 'package:flutter/material.dart';

import '../../l10n/app_localizations.dart';
import '../theme.dart';

/// Shuffle, previous, play or pause, next, repeat.
class TransportControls extends StatelessWidget {
  const TransportControls({
    super.key,
    required this.playing,
    required this.shuffle,
    required this.repeat,
    required this.onShuffle,
    required this.onPrevious,
    required this.onPlayPause,
    required this.onNext,
    required this.onRepeat,
  });

  final bool playing;
  final bool shuffle;

  /// `off`, `all` or `one`; anything else is shown as off.
  final String repeat;
  final VoidCallback onShuffle;
  final VoidCallback onPrevious;
  final VoidCallback onPlayPause;
  final VoidCallback onNext;
  final VoidCallback onRepeat;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final scheme = Theme.of(context).colorScheme;
    final repeatLabel = switch (repeat) {
      'all' => l.repeatAll,
      'one' => l.repeatOne,
      _ => l.repeatOff,
    };
    return Row(
      mainAxisAlignment: MainAxisAlignment.spaceBetween,
      children: [
        IconButton(
          tooltip: l.shuffle,
          isSelected: shuffle,
          onPressed: onShuffle,
          icon: const Icon(Icons.shuffle),
          selectedIcon: const Icon(Icons.shuffle_on_outlined),
          color: SegueColors.darkMuted,
          style: IconButton.styleFrom(minimumSize: const Size(48, 48)),
        ),
        IconButton(
          tooltip: l.previousTrack,
          onPressed: onPrevious,
          icon: const Icon(Icons.skip_previous, size: 32),
          style: IconButton.styleFrom(minimumSize: const Size(48, 48)),
        ),
        IconButton.filled(
          tooltip: playing ? l.pause : l.play,
          onPressed: onPlayPause,
          icon: Icon(playing ? Icons.pause : Icons.play_arrow, size: 30),
          style: IconButton.styleFrom(
            minimumSize: const Size(60, 60),
            backgroundColor: scheme.primary,
            foregroundColor: scheme.onPrimary,
          ),
        ),
        IconButton(
          tooltip: l.nextTrack,
          onPressed: onNext,
          icon: const Icon(Icons.skip_next, size: 32),
          style: IconButton.styleFrom(minimumSize: const Size(48, 48)),
        ),
        IconButton(
          tooltip: repeatLabel,
          isSelected: repeat == 'all' || repeat == 'one',
          onPressed: onRepeat,
          icon: Icon(repeat == 'one' ? Icons.repeat_one : Icons.repeat),
          selectedIcon: Icon(
            repeat == 'one' ? Icons.repeat_one_on : Icons.repeat_on,
          ),
          color: SegueColors.darkMuted,
          style: IconButton.styleFrom(minimumSize: const Size(48, 48)),
        ),
      ],
    );
  }
}
