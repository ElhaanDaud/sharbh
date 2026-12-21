import 'package:flutter/material.dart';

import '../net/gateway.dart';
import '../net/models.dart';

/// Read-only unified Git diff inspector for one live `srxd` worktree.
class DiffScreen extends StatefulWidget {
  const DiffScreen({
    super.key,
    required this.client,
    required this.worktrees,
    this.initialWorktreeId,
  });

  final GatewayClient client;
  final List<WorktreeRecord> worktrees;
  final String? initialWorktreeId;

  @override
  State<DiffScreen> createState() => _DiffScreenState();
}

class _DiffScreenState extends State<DiffScreen> {
  String? _selectedWorktreeId;
  bool _cached = false;
  bool _loading = false;
  String? _error;
  WorktreeDiffResp? _diff;

  @override
  void initState() {
    super.initState();
    _syncSelection();
    if (_selectedWorktreeId != null) {
      _loadDiff();
    }
  }

  @override
  void didUpdateWidget(covariant DiffScreen oldWidget) {
    super.didUpdateWidget(oldWidget);
    final changedInitial = widget.initialWorktreeId != oldWidget.initialWorktreeId;
    final prevSelection = _selectedWorktreeId;
    _syncSelection();
    if (changedInitial && widget.initialWorktreeId != null) {
      _selectedWorktreeId = widget.initialWorktreeId;
      _loadDiff();
    } else if (_selectedWorktreeId != prevSelection && _selectedWorktreeId != null) {
      _loadDiff();
    }
  }

  void _syncSelection() {
    final ids = widget.worktrees.map((w) => w.id).toSet();
    if (widget.initialWorktreeId != null && ids.contains(widget.initialWorktreeId)) {
      _selectedWorktreeId = widget.initialWorktreeId;
    } else if (_selectedWorktreeId == null || !ids.contains(_selectedWorktreeId)) {
      _selectedWorktreeId = widget.worktrees.isNotEmpty ? widget.worktrees.first.id : null;
    }
  }

  Future<void> _loadDiff() async {
    final id = _selectedWorktreeId;
    if (id == null || widget.client.token.isEmpty) return;
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final resp = await widget.client.worktreeDiff(id, cached: _cached);
      if (!mounted) return;
      setState(() {
        _diff = resp;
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

  Color _lineBg(BuildContext context, String line) {
    final scheme = Theme.of(context).colorScheme;
    if (line.startsWith('@@')) {
      return scheme.primary.withValues(alpha: 0.16);
    }
    if (line.startsWith('+') && !line.startsWith('+++')) {
      return Colors.green.withValues(alpha: 0.16);
    }
    if (line.startsWith('-') && !line.startsWith('---')) {
      return scheme.error.withValues(alpha: 0.16);
    }
    return Colors.transparent;
  }

  Color _lineFg(BuildContext context, String line) {
    final scheme = Theme.of(context).colorScheme;
    if (line.startsWith('@@')) {
      return scheme.primary;
    }
    if (line.startsWith('+') && !line.startsWith('+++')) {
      return Colors.green.shade300;
    }
    if (line.startsWith('-') && !line.startsWith('---')) {
      return scheme.error;
    }
    return scheme.onSurface;
  }

  @override
  Widget build(BuildContext context) {
    final lines = _diff?.diffUtf8.isNotEmpty == true
        ? _diff!.diffUtf8.split('\n')
        : const <String>[];

    return Scaffold(
      appBar: AppBar(
        title: const Text('Worktree Diff'),
        actions: [
          FilterChip(
            label: const Text('Staged'),
            selected: _cached,
            onSelected: (value) {
              setState(() => _cached = value);
              _loadDiff();
            },
          ),
          const SizedBox(width: 8),
          IconButton(
            tooltip: 'Refresh Diff',
            onPressed: _loadDiff,
            icon: const Icon(Icons.refresh),
          ),
        ],
      ),
      body: Column(
        children: [
          Padding(
            padding: const EdgeInsets.all(12),
            child: Row(
              children: [
                Expanded(
                  child: DropdownButtonFormField<String>(
                    initialValue: _selectedWorktreeId,
                    decoration: const InputDecoration(
                      labelText: 'Worktree',
                      border: OutlineInputBorder(),
                    ),
                    items: widget.worktrees
                        .map(
                          (wt) => DropdownMenuItem<String>(
                            value: wt.id,
                            child: Text('${wt.slug} (${wt.branch})'),
                          ),
                        )
                        .toList(),
                    onChanged: (value) {
                      setState(() => _selectedWorktreeId = value);
                      _loadDiff();
                    },
                  ),
                ),
                if (_diff?.truncated == true) ...[
                  const SizedBox(width: 12),
                  const Chip(label: Text('Truncated 256 KiB')),
                ],
              ],
            ),
          ),
          if (_error != null)
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 12),
              child: Text(
                _error!,
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
            ),
          if (_loading)
            const LinearProgressIndicator()
          else if (widget.worktrees.isEmpty)
            const Expanded(
              child: Center(child: Text('No worktrees available for diff.')),
            )
          else if (lines.isEmpty)
            const Expanded(
              child: Center(child: Text('No diff changes found.')),
            )
          else
            Expanded(
              child: SingleChildScrollView(
                padding: const EdgeInsets.all(12),
                child: SingleChildScrollView(
                  scrollDirection: Axis.horizontal,
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      for (final line in lines)
                        Container(
                          color: _lineBg(context, line),
                          padding: const EdgeInsets.symmetric(
                            horizontal: 8,
                            vertical: 1,
                          ),
                          child: Text(
                            line.isEmpty ? ' ' : line,
                            style: TextStyle(
                              fontFamily: 'monospace',
                              fontSize: 12,
                              color: _lineFg(context, line),
                            ),
                          ),
                        ),
                    ],
                  ),
                ),
              ),
            ),
        ],
      ),
    );
  }
}
