import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../data/remote/events.dart';
import '../../l10n/app_localizations.dart';
import '../../state/session.dart';
import '../theme.dart';
import '../widgets/commands.dart';
import '../widgets/cover_art.dart';

/// The desktop's queue: tap to jump, swipe to remove, drag the handle to
/// reorder. Changes come back through the events socket.
class QueuePanel extends ConsumerWidget {
  const QueuePanel({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = AppLocalizations.of(context);
    final queue =
        ref.watch(sessionProvider.select((s) => s.data?.queue)) ??
        const QueueModel();
    if (queue.items.isEmpty) {
      return Padding(
        padding: const EdgeInsets.symmetric(vertical: 16),
        child: Text(
          l.queueEmpty,
          style: const TextStyle(color: SegueColors.darkMuted),
        ),
      );
    }
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          l.upNext,
          style: const TextStyle(fontSize: 17, fontWeight: FontWeight.w600),
        ),
        const SizedBox(height: 7),
        ReorderableListView.builder(
          key: const ValueKey('queue-list'),
          shrinkWrap: true,
          physics: const NeverScrollableScrollPhysics(),
          buildDefaultDragHandles: false,
          itemCount: queue.items.length,
          onReorderItem: (oldIndex, newIndex) => sendCommand(
            context,
            ref,
            (api) => api.moveInQueue(oldIndex, newIndex),
          ),
          itemBuilder: (context, index) {
            final item = queue.items[index];
            final current = index == queue.current;
            return Dismissible(
              key: ValueKey('queue-${item.uid}'),
              direction: DismissDirection.endToStart,
              background: Container(
                color: Theme.of(context).colorScheme.errorContainer,
                alignment: Alignment.centerRight,
                padding: const EdgeInsets.only(right: 20),
                child: const Icon(Icons.delete_outline),
              ),
              onDismissed: (_) => sendCommand(
                context,
                ref,
                (api) => api.removeFromQueue(index),
              ),
              child: _QueueRow(
                item: item,
                index: index,
                current: current,
                onTap: () =>
                    sendCommand(context, ref, (api) => api.jump(index)),
              ),
            );
          },
        ),
      ],
    );
  }
}

class _QueueRow extends StatelessWidget {
  const _QueueRow({
    required this.item,
    required this.index,
    required this.current,
    required this.onTap,
  });

  final QueueEntry item;
  final int index;
  final bool current;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return Material(
      color: current ? const Color(0xFF2B2358) : Colors.transparent,
      borderRadius: BorderRadius.circular(6),
      child: InkWell(
        borderRadius: BorderRadius.circular(6),
        onTap: onTap,
        child: ConstrainedBox(
          constraints: const BoxConstraints(minHeight: 52),
          child: Row(
            children: [
              const SizedBox(width: 6),
              CoverArt(
                coverId: item.coverId,
                seed: item.title,
                size: 96,
                radius: 4,
                dimension: 38,
              ),
              const SizedBox(width: 10),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      item.title,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        fontSize: 13,
                        fontWeight: current ? FontWeight.w700 : FontWeight.w500,
                        color: current ? SegueColors.actionDark : null,
                      ),
                    ),
                    if (item.artist != null)
                      Text(
                        item.artist!,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: const TextStyle(
                          fontSize: 11,
                          color: SegueColors.darkMuted,
                        ),
                      ),
                  ],
                ),
              ),
              ReorderableDragStartListener(
                index: index,
                child: Semantics(
                  label: l.reorderTrack,
                  child: const SizedBox(
                    width: 44,
                    height: 44,
                    child: Icon(
                      Icons.drag_handle,
                      color: SegueColors.darkMuted,
                    ),
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
