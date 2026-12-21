import 'package:flutter/material.dart';

import '../net/gateway.dart';
import '../net/models.dart';

/// Worktree Kanban board and orchestration runs overview.
class BoardScreen extends StatelessWidget {
  const BoardScreen({
    super.key,
    required this.client,
    required this.worktrees,
    required this.runs,
    this.swarmEvents = const [],
    required this.onRefresh,
    this.onInspectDiff,
  });

  final GatewayClient client;
  final List<WorktreeRecord> worktrees;
  final List<RunRecord> runs;
  final List<SwarmPushEvent> swarmEvents;
  final Future<void> Function() onRefresh;
  final void Function(String worktreeId)? onInspectDiff;

  static const List<String> _states = [
    'todo',
    'in-progress',
    'in-review',
    'completed',
  ];

  Future<void> _showCreateDialog(BuildContext context) async {
    final controller = TextEditingController();
    final slug = await showDialog<String>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('New Worktree'),
        content: TextField(
          controller: controller,
          decoration: const InputDecoration(hintText: 'slug-name'),
          autofocus: true,
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(ctx).pop(),
            child: const Text('Cancel'),
          ),
          FilledButton(
            onPressed: () => Navigator.of(ctx).pop(controller.text.trim()),
            child: const Text('Create'),
          ),
        ],
      ),
    );
    controller.dispose();
    if (slug != null && slug.isNotEmpty) {
      await client.createWorktree(slug);
      await onRefresh();
    }
  }

  Future<void> _showCreateRunDialog(BuildContext context) async {
    final controller = TextEditingController();
    final name = await showDialog<String>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Start Run'),
        content: TextField(
          controller: controller,
          decoration: const InputDecoration(hintText: 'run-name'),
          autofocus: true,
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(ctx).pop(),
            child: const Text('Cancel'),
          ),
          FilledButton(
            onPressed: () => Navigator.of(ctx).pop(controller.text.trim()),
            child: const Text('Start'),
          ),
        ],
      ),
    );
    controller.dispose();
    if (name != null && name.isNotEmpty) {
      await client.createRun(
        name,
        worktreeId: worktrees.isNotEmpty ? worktrees.first.id : null,
      );
      await onRefresh();
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('Worktrees & Runs'),
        actions: [
          IconButton(
            tooltip: 'Refresh',
            onPressed: onRefresh,
            icon: const Icon(Icons.refresh),
          ),
          if (!client.tvKiosk)
            IconButton(
              tooltip: 'Start Run',
              onPressed: () => _showCreateRunDialog(context),
              icon: const Icon(Icons.play_arrow),
            ),
          if (!client.tvKiosk)
            IconButton(
              tooltip: 'New Worktree',
              onPressed: () => _showCreateDialog(context),
              icon: const Icon(Icons.add),
            ),
        ],
      ),
      body: ListView(
        padding: const EdgeInsets.all(12),
        children: [
          if (swarmEvents.isNotEmpty) ...[
            Text('Live Events (${swarmEvents.length})',
                style: Theme.of(context).textTheme.titleMedium),
            const SizedBox(height: 8),
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: swarmEvents.reversed
                  .take(4)
                  .map(
                    (ev) => Chip(
                      avatar: Icon(
                        ev.isPlanEvent ? Icons.account_tree_outlined : Icons.bolt,
                        size: 16,
                      ),
                      label: Text('[${ev.kind}] ${ev.taskKey} (${ev.status})'),
                    ),
                  )
                  .toList(),
            ),
            const SizedBox(height: 16),
          ],
          if (runs.isNotEmpty) ...[
            Text('Runs (${runs.length})',
                style: Theme.of(context).textTheme.titleMedium),
            const SizedBox(height: 8),
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: runs
                  .map(
                    (r) => !client.tvKiosk && r.status == 'active'
                        ? InputChip(
                            label: Text('${r.name} (${r.status})'),
                            deleteIcon: const Icon(
                              Icons.stop_circle_outlined,
                              size: 18,
                            ),
                            deleteButtonTooltipMessage: 'Stop Run',
                            onDeleted: () async {
                              await client.updateRun(r.id, 'stopped');
                              await onRefresh();
                            },
                          )
                        : Chip(
                            label: Text('${r.name} (${r.status})'),
                          ),
                  )
                  .toList(),
            ),
            const SizedBox(height: 16),
          ],
          for (final state in _states) ...[
            _StateSection(
              title: state,
              items: worktrees.where((w) => w.cardState == state).toList(),
              client: client,
              onRefresh: onRefresh,
              onInspectDiff: onInspectDiff,
            ),
            const SizedBox(height: 12),
          ],
        ],
      ),
    );
  }
}

class _StateSection extends StatelessWidget {
  const _StateSection({
    required this.title,
    required this.items,
    required this.client,
    required this.onRefresh,
    this.onInspectDiff,
  });

  final String title;
  final List<WorktreeRecord> items;
  final GatewayClient client;
  final Future<void> Function() onRefresh;
  final void Function(String worktreeId)? onInspectDiff;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text('$title (${items.length})',
            style: Theme.of(context).textTheme.titleSmall),
        const SizedBox(height: 6),
        if (items.isEmpty)
          const Text('No worktrees in this column.')
        else
          for (final wt in items)
            Card(
              child: ListTile(
                title: Text(wt.slug),
                subtitle: Text('${wt.branch} — ${wt.path}'),
                onTap: onInspectDiff != null ? () => onInspectDiff!(wt.id) : null,
                trailing: client.tvKiosk
                    ? Chip(label: Text(wt.cardState))
                    : PopupMenuButton<String>(
                        onSelected: (next) async {
                          if (next == '__diff__') {
                            onInspectDiff?.call(wt.id);
                            return;
                          }
                          if (next == '__remove__') {
                            await client.removeWorktree(wt.id, force: false);
                            await onRefresh();
                            return;
                          }
                          await client.updateWorktreeCard(wt.id, next);
                          await onRefresh();
                        },
                        itemBuilder: (ctx) => const [
                          PopupMenuItem(
                            value: '__diff__',
                            child: Text('View Diff'),
                          ),
                          PopupMenuItem(value: 'todo', child: Text('Todo')),
                          PopupMenuItem(
                              value: 'in-progress', child: Text('In Progress')),
                          PopupMenuItem(
                              value: 'in-review', child: Text('In Review')),
                          PopupMenuItem(
                              value: 'completed', child: Text('Completed')),
                          PopupMenuItem(
                            value: '__remove__',
                            child: Text('Remove'),
                          ),
                        ],
                      ),
              ),
            ),
      ],
    );
  }
}
