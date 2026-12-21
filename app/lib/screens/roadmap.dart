import 'package:flutter/material.dart';

import '../net/gateway.dart';
import '../net/models.dart';

/// Read-only Mermaid project-management DAG and roadmap screen.
class RoadmapScreen extends StatefulWidget {
  const RoadmapScreen({
    super.key,
    required this.client,
  });

  final GatewayClient client;

  @override
  State<RoadmapScreen> createState() => _RoadmapScreenState();
}

class _RoadmapScreenState extends State<RoadmapScreen> {
  bool _loading = false;
  bool _directionLr = false;
  String? _error;
  PlanDagGraph? _graph;

  @override
  void initState() {
    super.initState();
    if (widget.client.token.isNotEmpty) {
      _loadGraph();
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
      if (!mounted) return;
      setState(() {
        _graph = resp.parseDag();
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

  Color _statusColor(BuildContext context, String status) {
    final scheme = Theme.of(context).colorScheme;
    return switch (status) {
      'done' => Colors.green,
      'blocked' || 'failed' => scheme.error,
      'in-progress' || 'active' => scheme.primary,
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

    return Scaffold(
      appBar: AppBar(
        title: const Text('Roadmap DAG'),
        actions: [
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
