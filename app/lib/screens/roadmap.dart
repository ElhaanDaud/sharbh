import 'package:flutter/material.dart';

import '../net/gateway.dart';
import '../net/models.dart';

const List<String> _canonicalPlanStatuses = [
  'backlog',
  'todo',
  'in_progress',
  'in_review',
  'blocked',
  'done',
  'cancelled',
];

/// Interactive Mermaid project-management DAG and roadmap screen.
class RoadmapScreen extends StatefulWidget {
  const RoadmapScreen({
    super.key,
    required this.client,
    this.livePlanItems = const [],
    this.livePlanMermaid = '',
    this.liveSwarmEvents = const [],
  });

  final GatewayClient client;
  final List<PlanListItem> livePlanItems;
  final String livePlanMermaid;
  final List<SwarmPushEvent> liveSwarmEvents;

  @override
  State<RoadmapScreen> createState() => _RoadmapScreenState();
}

class _RoadmapScreenState extends State<RoadmapScreen> {
  bool _loading = false;
  bool _directionLr = false;
  String? _error;
  PlanDagGraph? _graph;
  List<PlanListItem> _items = const [];

  @override
  void initState() {
    super.initState();
    if (widget.livePlanMermaid.trim().isNotEmpty) {
      _graph = PlanGraphResp(mermaid: widget.livePlanMermaid, markdown: '').parseDag();
    }
    if (widget.livePlanItems.isNotEmpty) {
      _items = widget.livePlanItems;
    }
    if (_graph == null && widget.client.token.isNotEmpty) {
      _loadGraph();
    }
  }

  @override
  void didUpdateWidget(covariant RoadmapScreen oldWidget) {
    super.didUpdateWidget(oldWidget);
    final mermaidChanged = widget.livePlanMermaid != oldWidget.livePlanMermaid;
    final itemsChanged = widget.livePlanItems != oldWidget.livePlanItems;
    if (mermaidChanged || itemsChanged) {
      setState(() {
        if (widget.livePlanMermaid.trim().isNotEmpty) {
          _graph = PlanGraphResp(mermaid: widget.livePlanMermaid, markdown: '').parseDag();
        }
        _items = widget.livePlanItems;
        _error = null;
      });
    }
  }

  Future<void> _loadGraph() async {
    if (widget.client.token.isEmpty) return;
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final resp = await widget.client.planGraph();
      List<PlanListItem> items = _items;
      try {
        final listResp = await widget.client.listPlanItems();
        items = listResp.items;
      } catch (_) {
        // Keep rendering DAG even if older gateway lacks /api/v1/plan/items.
      }
      if (!mounted) return;
      setState(() {
        _graph = resp.parseDag();
        _items = items;
        _loading = false;
      });
    } catch (err) {
      if (!mounted) return;
      setState(() {
        _error = err.toString();
        _loading = false;
      });
    }
  }

  Future<void> _runMutation(Future<PlanMutationResp> Function() action) async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      await action();
      await _loadGraph();
    } catch (err) {
      if (!mounted) return;
      setState(() {
        _error = err.toString();
        _loading = false;
      });
    }
  }

  Future<void> _showCreateTaskDialog() async {
    final keyCtl = TextEditingController();
    final titleCtl = TextEditingController();
    String priority = 'p2';
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, setLocal) => AlertDialog(
          title: const Text('New Plan Task'),
          content: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              TextField(
                controller: keyCtl,
                decoration: const InputDecoration(
                  labelText: 'Task Key (e.g. t-new-task)',
                ),
              ),
              const SizedBox(height: 8),
              TextField(
                controller: titleCtl,
                decoration: const InputDecoration(labelText: 'Title'),
              ),
              const SizedBox(height: 8),
              DropdownButtonFormField<String>(
                initialValue: priority,
                decoration: const InputDecoration(labelText: 'Priority'),
                items: const ['p0', 'p1', 'p2', 'p3']
                    .map((p) => DropdownMenuItem(value: p, child: Text(p)))
                    .toList(),
                onChanged: (v) {
                  if (v != null) setLocal(() => priority = v);
                },
              ),
            ],
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.of(ctx).pop(false),
              child: const Text('Cancel'),
            ),
            FilledButton(
              onPressed: () => Navigator.of(ctx).pop(true),
              child: const Text('Create'),
            ),
          ],
        ),
      ),
    );
    final key = keyCtl.text.trim();
    final title = titleCtl.text.trim();
    keyCtl.dispose();
    titleCtl.dispose();
    if (confirmed == true && key.isNotEmpty && title.isNotEmpty) {
      await _runMutation(
        () => widget.client.createPlanTask(key, title, priority: priority),
      );
    }
  }

  Future<void> _showDependencyDialog(PlanListItem item) async {
    final candidates = _items.where((c) => c.key != item.key).toList();
    if (candidates.isEmpty) return;
    await showDialog<void>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text('Dependencies for ${item.key}'),
        content: SizedBox(
          width: 300,
          child: ListView(
            shrinkWrap: true,
            children: [
              for (final other in candidates)
                ListTile(
                  dense: true,
                  title: Text(other.key),
                  subtitle: Text(other.title),
                  trailing: item.dependsOn.contains(other.key)
                      ? TextButton(
                          onPressed: () {
                            Navigator.of(ctx).pop();
                            _runMutation(
                              () => widget.client
                                  .removePlanDependency(item.key, other.key),
                            );
                          },
                          child: const Text('Remove'),
                        )
                      : TextButton(
                          onPressed: () {
                            Navigator.of(ctx).pop();
                            _runMutation(
                              () => widget.client
                                  .addPlanDependency(item.key, other.key),
                            );
                          },
                          child: const Text('Add'),
                        ),
                ),
            ],
          ),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(ctx).pop(),
            child: const Text('Close'),
          ),
        ],
      ),
    );
  }

  Color _statusColor(BuildContext context, String status) {
    final scheme = Theme.of(context).colorScheme;
    return switch (status) {
      'done' => Colors.green,
      'blocked' || 'failed' => scheme.error,
      'in_progress' || 'in-progress' || 'in_review' || 'in-review' || 'active' =>
        scheme.primary,
      'backlog' => Colors.amber,
      _ => scheme.secondary,
    };
  }

  @override
  Widget build(BuildContext context) {
    final graph = _graph;
    final layers = <int, List<PlanDagNode>>{};
    if (graph != null) {
      for (final node in graph.nodes) {
        layers.putIfAbsent(node.layer, () => <PlanDagNode>[]).add(node);
      }
    }
    final sortedLayers = layers.keys.toList()..sort();
    final readOnly = widget.client.tvKiosk;

    return Scaffold(
      appBar: AppBar(
        title: const Text('Roadmap DAG'),
        actions: [
          if (!readOnly)
            IconButton(
              tooltip: 'New Task',
              onPressed: _showCreateTaskDialog,
              icon: const Icon(Icons.add),
            ),
          FilterChip(
            label: Text(_directionLr ? 'LR' : 'TD'),
            selected: _directionLr,
            onSelected: (val) => setState(() => _directionLr = val),
          ),
          const SizedBox(width: 8),
          IconButton(
            tooltip: 'Refresh Roadmap',
            onPressed: _loadGraph,
            icon: const Icon(Icons.refresh),
          ),
        ],
      ),
      body: Column(
        children: [
          if (_loading) const LinearProgressIndicator(),
          if (_error != null)
            Padding(
              padding: const EdgeInsets.all(12),
              child: Text(
                _error!,
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
            ),
          if (graph != null && graph.cycleEdges > 0)
            Container(
              width: double.infinity,
              margin: const EdgeInsets.fromLTRB(12, 8, 12, 0),
              padding: const EdgeInsets.all(10),
              decoration: BoxDecoration(
                color: Theme.of(context).colorScheme.errorContainer,
                borderRadius: BorderRadius.circular(8),
              ),
              child: Text(
                'Warning: ${graph.cycleEdges} cycle edge(s) detected.',
                style: TextStyle(
                  color: Theme.of(context).colorScheme.onErrorContainer,
                  fontWeight: FontWeight.w600,
                ),
              ),
            ),
          if (graph == null || graph.nodes.isEmpty)
            const Expanded(
              child: Center(
                child: Text('No roadmap nodes loaded. Tap refresh to load.'),
              ),
            )
          else
            Expanded(
              child: ListView(
                padding: const EdgeInsets.all(12),
                children: [
                  Wrap(
                    spacing: 8,
                    runSpacing: 8,
                    children: [
                      Chip(label: Text('${graph.nodes.length} nodes')),
                      Chip(label: Text('${graph.edges.length} edges')),
                      if (graph.autoCollapsed)
                        const Chip(label: Text('Capped at 250 nodes')),
                    ],
                  ),
                  const SizedBox(height: 12),
                  SingleChildScrollView(
                    scrollDirection: Axis.horizontal,
                    child: _directionLr
                        ? Row(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              for (final layer in sortedLayers)
                                _LayerColumn(
                                  layer: layer,
                                  nodes: layers[layer]!,
                                  statusColor: (s) => _statusColor(context, s),
                                ),
                            ],
                          )
                        : Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              for (final layer in sortedLayers)
                                _LayerColumn(
                                  layer: layer,
                                  nodes: layers[layer]!,
                                  statusColor: (s) => _statusColor(context, s),
                                ),
                            ],
                          ),
                  ),
                  if (!readOnly && _items.isNotEmpty) ...[
                    const SizedBox(height: 12),
                    Text(
                      'Plan Tasks',
                      style: Theme.of(context).textTheme.titleSmall,
                    ),
                    const SizedBox(height: 6),
                    for (final item in _items)
                      Card(
                        margin: const EdgeInsets.only(bottom: 6),
                        child: ListTile(
                          dense: true,
                          title: Text('${item.key} - ${item.title}'),
                          subtitle: Text(
                            item.dependsOn.isEmpty
                                ? 'No dependencies'
                                : 'Depends on: ${item.dependsOn.join(', ')}',
                          ),
                          trailing: Wrap(
                            spacing: 4,
                            crossAxisAlignment: WrapCrossAlignment.center,
                            children: [
                              IconButton(
                                tooltip: 'Edit Dependencies',
                                icon: const Icon(Icons.link, size: 18),
                                onPressed: () => _showDependencyDialog(item),
                              ),
                              PopupMenuButton<String>(
                                tooltip: 'Change Status',
                                onSelected: (status) => _runMutation(
                                  () => widget.client.setPlanTaskStatus(
                                    item.key,
                                    status,
                                    expectedBlake3Hex: item.contentBlake3Hex,
                                  ),
                                ),
                                itemBuilder: (_) => _canonicalPlanStatuses
                                    .map(
                                      (s) => PopupMenuItem(
                                        value: s,
                                        child: Text(s),
                                      ),
                                    )
                                    .toList(),
                                child: Chip(label: Text(item.status)),
                              ),
                            ],
                          ),
                        ),
                      ),
                  ],
                  const SizedBox(height: 12),
                  Text(
                    'Dependencies',
                    style: Theme.of(context).textTheme.titleSmall,
                  ),
                  const SizedBox(height: 6),
                  Wrap(
                    spacing: 8,
                    runSpacing: 6,
                    children: [
                      for (final edge in graph.edges)
                        Chip(
                          label: Text(
                            edge.cycleConflict
                                ? '${edge.from} -> ${edge.to} [CYCLE]'
                                : '${edge.from} -> ${edge.to}',
                          ),
                          side: edge.cycleConflict
                              ? BorderSide(color: Theme.of(context).colorScheme.error)
                              : null,
                        ),
                    ],
                  ),
                  const SizedBox(height: 12),
                  Text(
                    'Live Plan & Swarm Events',
                    style: Theme.of(context).textTheme.titleSmall,
                  ),
                  const SizedBox(height: 6),
                  if (widget.liveSwarmEvents.isEmpty)
                    const Text('No live events yet. Plan edits and swarm waves appear here.')
                  else
                    Card(
                      child: Column(
                        children: [
                          for (final ev in widget.liveSwarmEvents.reversed.take(6))
                            ListTile(
                              dense: true,
                              leading: Icon(
                                ev.isPlanEvent ? Icons.account_tree_outlined : Icons.bolt,
                                size: 18,
                                color: ev.isPlanEvent
                                    ? Theme.of(context).colorScheme.primary
                                    : Theme.of(context).colorScheme.secondary,
                              ),
                              title: Text('#${ev.seq} [${ev.kind}] ${ev.taskKey} (${ev.status})'),
                              subtitle: ev.summary.isNotEmpty ? Text(ev.summary) : null,
                            ),
                        ],
                      ),
                    ),
                  const SizedBox(height: 12),
                  ExpansionTile(
                    title: const Text('Sanitized Mermaid Source'),
                    children: [
                      Container(
                        width: double.infinity,
                        padding: const EdgeInsets.all(10),
                        decoration: BoxDecoration(
                          color: Theme.of(context).colorScheme.surfaceContainerHighest,
                          borderRadius: BorderRadius.circular(8),
                        ),
                        child: SelectableText(
                          graph.sanitizedMermaid,
                          style: const TextStyle(
                            fontFamily: 'monospace',
                            fontSize: 12,
                          ),
                        ),
                      ),
                    ],
                  ),
                ],
              ),
            ),
        ],
      ),
    );
  }
}

class _LayerColumn extends StatelessWidget {
  const _LayerColumn({
    required this.layer,
    required this.nodes,
    required this.statusColor,
  });

  final int layer;
  final List<PlanDagNode> nodes;
  final Color Function(String status) statusColor;

  @override
  Widget build(BuildContext context) {
    return Container(
      width: 260,
      margin: const EdgeInsets.only(right: 10, bottom: 10),
      padding: const EdgeInsets.all(10),
      decoration: BoxDecoration(
        border: Border.all(color: Theme.of(context).colorScheme.outlineVariant),
        borderRadius: BorderRadius.circular(10),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            'Layer $layer',
            style: Theme.of(context).textTheme.labelMedium,
          ),
          const SizedBox(height: 6),
          for (final node in nodes)
            Card(
              margin: const EdgeInsets.only(bottom: 6),
              child: ListTile(
                dense: true,
                title: Text(node.label),
                subtitle: Text(node.id),
                trailing: Text(
                  node.status.toUpperCase(),
                  style: TextStyle(
                    fontSize: 11,
                    fontWeight: FontWeight.w700,
                    color: statusColor(node.status),
                  ),
                ),
              ),
            ),
        ],
      ),
    );
  }
}
