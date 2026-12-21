/// Strongly typed Dart models matching `srx-proto` daemon RPC JSON schemas.
class WorktreeRecord {
  const WorktreeRecord({
    required this.id,
    required this.slug,
    required this.branch,
    required this.path,
    required this.baseRef,
    required this.cardState,
  });

  final String id;
  final String slug;
  final String branch;
  final String path;
  final String baseRef;
  final String cardState;

  factory WorktreeRecord.fromJson(Map<String, dynamic> json) => WorktreeRecord(
        id: json['id'] as String? ?? '',
        slug: json['slug'] as String? ?? '',
        branch: json['branch'] as String? ?? '',
        path: json['path'] as String? ?? '',
        baseRef: json['base_ref'] as String? ?? 'HEAD',
        cardState: json['card_state'] as String? ?? 'todo',
      );
}

class RunRecord {
  const RunRecord({
    required this.id,
    required this.name,
    required this.maxDepth,
    required this.status,
  });

  final String id;
  final String name;
  final int maxDepth;
  final String status;

  factory RunRecord.fromJson(Map<String, dynamic> json) => RunRecord(
        id: json['id'] as String? ?? '',
        name: json['name'] as String? ?? '',
        maxDepth: (json['max_depth'] as num?)?.toInt() ?? 4,
        status: json['status'] as String? ?? 'active',
      );
}

class TaskRecord {
  const TaskRecord({
    required this.id,
    required this.runId,
    required this.title,
    required this.status,
    this.note,
  });

  final String id;
  final String runId;
  final String title;
  final String status;
  final String? note;

  factory TaskRecord.fromJson(Map<String, dynamic> json) => TaskRecord(
        id: json['id'] as String? ?? '',
        runId: json['run_id'] as String? ?? '',
        title: json['title'] as String? ?? '',
        status: json['status'] as String? ?? 'pending',
        note: json['note'] as String?,
      );
}

class LiveSessionInfo {
  const LiveSessionInfo({
    required this.sessionId,
    required this.program,
    required this.cwd,
    required this.pid,
    required this.cols,
    required this.rows,
    required this.alive,
    this.exitCode,
  });

  final String sessionId;
  final String program;
  final String cwd;
  final int pid;
  final int cols;
  final int rows;
  final bool alive;
  final int? exitCode;

  factory LiveSessionInfo.fromJson(Map<String, dynamic> json) => LiveSessionInfo(
        sessionId: json['session_id'] as String? ?? '',
        program: json['program'] as String? ?? '/bin/sh',
        cwd: json['cwd'] as String? ?? '',
        pid: (json['pid'] as num?)?.toInt() ?? 0,
        cols: (json['cols'] as num?)?.toInt() ?? 80,
        rows: (json['rows'] as num?)?.toInt() ?? 24,
        alive: json['alive'] as bool? ?? false,
        exitCode: (json['exit_code'] as num?)?.toInt(),
      );
}

class PendingApprovalRecord {
  const PendingApprovalRecord({
    required this.id,
    required this.title,
    required this.scope,
    required this.status,
    this.sessionId,
  });

  final String id;
  final String title;
  final String scope;
  final String status;
  final String? sessionId;

  factory PendingApprovalRecord.fromJson(Map<String, dynamic> json) =>
      PendingApprovalRecord(
        id: json['id'] as String? ?? '',
        title: json['title'] as String? ?? '',
        scope: json['scope'] as String? ?? '',
        status: json['status'] as String? ?? 'pending',
        sessionId: json['session_id'] as String?,
      );
}

class GateRecord {
  const GateRecord({
    required this.id,
    required this.runId,
    required this.question,
    required this.options,
    required this.status,
    this.decision,
  });

  final String id;
  final String runId;
  final String question;
  final List<String> options;
  final String status;
  final String? decision;

  factory GateRecord.fromJson(Map<String, dynamic> json) => GateRecord(
        id: json['id'] as String? ?? '',
        runId: json['run_id'] as String? ?? '',
        question: json['question'] as String? ?? '',
        options: (json['options'] as List<dynamic>? ?? const [])
            .map((e) => e.toString())
            .toList(),
        status: json['status'] as String? ?? 'open',
        decision: json['decision'] as String?,
      );
}

class PairedDeviceRecord {
  const PairedDeviceRecord({
    required this.id,
    required this.surface,
    required this.ticketCode,
    required this.revoked,
  });

  final String id;
  final String surface;
  final String ticketCode;
  final bool revoked;

  factory PairedDeviceRecord.fromJson(Map<String, dynamic> json) =>
      PairedDeviceRecord(
        id: json['id'] as String? ?? '',
        surface: json['surface'] as String? ?? 'mobile',
        ticketCode: json['ticket_code'] as String? ?? '',
        revoked: json['revoked'] as bool? ?? false,
      );
}

class WorktreeDiffResp {
  const WorktreeDiffResp({
    required this.worktreeId,
    required this.diffUtf8,
    required this.truncated,
  });

  final String worktreeId;
  final String diffUtf8;
  final bool truncated;

  factory WorktreeDiffResp.fromJson(Map<String, dynamic> json) =>
      WorktreeDiffResp(
        worktreeId: json['worktree_id'] as String? ?? '',
        diffUtf8: json['diff_utf8'] as String? ?? '',
        truncated: json['truncated'] as bool? ?? false,
      );
}

class PlanDagNode {
  const PlanDagNode({
    required this.id,
    required this.label,
    required this.status,
    required this.layer,
    required this.order,
  });

  final String id;
  final String label;
  final String status;
  final int layer;
  final int order;
}

class PlanDagEdge {
  const PlanDagEdge({
    required this.from,
    required this.to,
    this.cycleConflict = false,
  });

  final String from;
  final String to;
  final bool cycleConflict;
}

class PlanDagGraph {
  const PlanDagGraph({
    required this.nodes,
    required this.edges,
    required this.cycleEdges,
    required this.sanitizedMermaid,
    required this.autoCollapsed,
  });

  final List<PlanDagNode> nodes;
  final List<PlanDagEdge> edges;
  final int cycleEdges;
  final String sanitizedMermaid;
  final bool autoCollapsed;
}

class PlanGraphResp {
  const PlanGraphResp({
    required this.mermaid,
    required this.markdown,
  });

  final String mermaid;
  final String markdown;

  static const int maxNodes = 250;
  static const int maxBytes = 32 * 1024;

  factory PlanGraphResp.fromJson(Map<String, dynamic> json) => PlanGraphResp(
        mermaid: json['mermaid'] as String? ?? '',
        markdown: json['markdown'] as String? ?? '',
      );

  /// Sanitizes and parses the Mermaid flowchart into a bounded layered DAG.
  PlanDagGraph parseDag() {
    final source = mermaid.isNotEmpty ? mermaid : markdown;
    final stripped = _stripMermaidFence(source);
    final sanitizedLines = <String>[];
    final bytes = stripped.length > maxBytes ? stripped.substring(0, maxBytes) : stripped;

    for (final line in bytes.split('\n')) {
      final trimmed = line.trim();
      if (_isDangerousMermaidLine(trimmed)) continue;
      sanitizedLines.add(line);
    }

    final nodeIds = <String>[];
    final nodeLabels = <String, String>{};
    final nodeStatuses = <String, String>{};
    final rawEdges = <({String from, String to})>[];

    void upsertNode(String id, String? label, String? status) {
      if (!nodeLabels.containsKey(id)) {
        if (nodeIds.length >= maxNodes) return;
        nodeIds.add(id);
        nodeLabels[id] = label ?? id;
        nodeStatuses[id] = status ?? 'todo';
      } else {
        if (label != null) nodeLabels[id] = label;
        if (status != null) nodeStatuses[id] = status;
      }
    }

    for (final rawLine in sanitizedLines) {
      final trimmed = rawLine.trim();
      final lower = trimmed.toLowerCase();
      if (trimmed.isEmpty ||
          trimmed.startsWith('%%') ||
          lower.startsWith('flowchart ') ||
          lower == 'flowchart' ||
          lower.startsWith('graph ') ||
          lower == 'graph' ||
          lower.startsWith('subgraph ') ||
          lower == 'end' ||
          lower.startsWith('direction ') ||
          lower.startsWith('classdef ') ||
          lower.startsWith('class ') ||
          lower.startsWith('style ') ||
          lower.startsWith('linkstyle ')) {
        continue;
      }

      final op = _findEdgeOp(trimmed);
      if (op != null) {
        final lhs = _parseNodeToken(trimmed.substring(0, op.index).trim());
        final rhs = _parseNodeToken(trimmed.substring(op.index + op.length).trim());
        if (lhs != null && rhs != null) {
          upsertNode(lhs.id, lhs.label, lhs.status);
          upsertNode(rhs.id, rhs.label, rhs.status);
          if (nodeLabels.containsKey(lhs.id) && nodeLabels.containsKey(rhs.id)) {
            rawEdges.add((from: lhs.id, to: rhs.id));
          }
        }
      } else {
        final node = _parseNodeToken(trimmed);
        if (node != null) {
          upsertNode(node.id, node.label, node.status);
        }
      }
    }

    final layers = <String, int>{for (final id in nodeIds) id: 0};
    final maxIters = nodeIds.isEmpty ? 1 : (nodeIds.length > maxNodes ? maxNodes : nodeIds.length);
    for (var iter = 0; iter < maxIters; iter++) {
      var changed = false;
      for (final edge in rawEdges) {
        final fromLayer = layers[edge.from];
        final toLayer = layers[edge.to];
        if (fromLayer != null && toLayer != null && fromLayer + 1 > toLayer && fromLayer + 1 <= maxIters) {
          layers[edge.to] = fromLayer + 1;
          changed = true;
        }
      }
      if (!changed) break;
    }

    var cycleCount = 0;
    final edges = <PlanDagEdge>[];
    for (final edge in rawEdges) {
      final fromLayer = layers[edge.from] ?? 0;
      final toLayer = layers[edge.to] ?? 0;
      final isCycle = edge.from == edge.to || fromLayer >= toLayer;
      if (isCycle) cycleCount++;
      edges.add(PlanDagEdge(from: edge.from, to: edge.to, cycleConflict: isCycle));
    }

    final perLayerCounts = <int, int>{};
    final nodes = <PlanDagNode>[];
    for (final id in nodeIds) {
      final layer = layers[id] ?? 0;
      final order = perLayerCounts[layer] ?? 0;
      perLayerCounts[layer] = order + 1;
      nodes.add(
        PlanDagNode(
          id: id,
          label: nodeLabels[id] ?? id,
          status: nodeStatuses[id] ?? 'todo',
          layer: layer,
          order: order,
        ),
      );
    }

    return PlanDagGraph(
      nodes: nodes,
      edges: edges,
      cycleEdges: cycleCount,
      sanitizedMermaid: sanitizedLines.join('\n'),
      autoCollapsed: nodeIds.length >= maxNodes,
    );
  }

  static String _stripMermaidFence(String raw) {
    final trimmed = raw.trim();
    if (trimmed.startsWith('```mermaid')) {
      final body = trimmed.substring('```mermaid'.length).trimLeft();
      final end = body.lastIndexOf('```');
      return (end >= 0 ? body.substring(0, end) : body).trim();
    }
    if (trimmed.startsWith('```')) {
      final body = trimmed.substring(3).trimLeft();
      final end = body.lastIndexOf('```');
      return (end >= 0 ? body.substring(0, end) : body).trim();
    }
    return trimmed;
  }

  static bool _isDangerousMermaidLine(String trimmed) {
    final lower = trimmed.toLowerCase();
    final withoutArrows = trimmed
        .replaceAll('-.->', '')
        .replaceAll('-->', '')
        .replaceAll('==>', '')
        .replaceAll('->', '');
    return lower == 'click' ||
        lower.startsWith('click ') ||
        lower.startsWith('click\t') ||
        lower.startsWith('%%{') ||
        lower.contains('href') ||
        lower.contains('javascript:') ||
        lower.contains('vbscript:') ||
        lower.contains('data:') ||
        lower.contains('url(') ||
        lower.contains('callback') ||
        lower.contains('&#') ||
        trimmed.contains('<') ||
        withoutArrows.contains('>');
  }

  static ({int index, int length})? _findEdgeOp(String line) {
    var inQuotes = false;
    for (var i = 0; i < line.length; i++) {
      if (line[i] == '"') {
        inQuotes = !inQuotes;
        continue;
      }
      if (!inQuotes) {
        if (line.startsWith('-.->', i)) return (index: i, length: 4);
        if (line.startsWith('-->', i) || line.startsWith('==>', i)) {
          return (index: i, length: 3);
        }
      }
    }
    return null;
  }

  static ({String id, String? label, String? status})? _parseNodeToken(String raw) {
    var token = raw.trim();
    while (token.endsWith(';')) {
      token = token.substring(0, token.length - 1).trim();
    }
    if (token.isEmpty) return null;
    if (token.startsWith('|')) {
      final endPipe = token.indexOf('|', 1);
      if (endPipe > 0) {
        token = token.substring(endPipe + 1).trim();
      }
    }
    String idPart = token;
    String? rawLabel;
    final brk = token.indexOf('[');
    final paren = token.indexOf('(');
    if (brk >= 0) {
      idPart = token.substring(0, brk);
      var inner = token.substring(brk + 1);
      if (inner.endsWith(']')) inner = inner.substring(0, inner.length - 1);
      inner = inner.trim();
      if (inner.startsWith('"') && inner.endsWith('"') && inner.length >= 2) {
        inner = inner.substring(1, inner.length - 1);
      }
      rawLabel = inner;
    } else if (paren >= 0) {
      idPart = token.substring(0, paren);
      var inner = token.substring(paren + 1);
      if (inner.endsWith(')')) inner = inner.substring(0, inner.length - 1);
      inner = inner.trim();
      if (inner.startsWith('"') && inner.endsWith('"') && inner.length >= 2) {
        inner = inner.substring(1, inner.length - 1);
      }
      rawLabel = inner;
    }
    final id = idPart.trim();
    if (id.isEmpty || !RegExp(r'^[A-Za-z0-9_-]+$').hasMatch(id)) return null;
    if (rawLabel == null) return (id: id, label: null, status: null);
    final trimmedLabel = rawLabel.trim();
    if (trimmedLabel.startsWith('[')) {
      final endTag = trimmedLabel.indexOf(']');
      if (endTag > 1) {
        final status = trimmedLabel.substring(1, endTag).trim().toLowerCase();
        final label = trimmedLabel.substring(endTag + 1).trim();
        return (
          id: id,
          label: label.isEmpty ? trimmedLabel : label,
          status: status,
        );
      }
    }
    return (id: id, label: trimmedLabel, status: 'todo');
  }
}

class PlanListItem {
  const PlanListItem({
    required this.key,
    required this.kind,
    required this.title,
    required this.status,
    required this.priority,
    this.epic,
    this.dependsOn = const [],
    this.labels = const [],
    required this.contentBlake3Hex,
  });

  final String key;
  final String kind;
  final String title;
  final String status;
  final String priority;
  final String? epic;
  final List<String> dependsOn;
  final List<String> labels;
  final String contentBlake3Hex;

  factory PlanListItem.fromJson(Map<String, dynamic> json) => PlanListItem(
        key: json['key'] as String? ?? '',
        kind: json['kind'] as String? ?? 'task',
        title: json['title'] as String? ?? '',
        status: json['status'] as String? ?? 'todo',
        priority: json['priority'] as String? ?? 'p2',
        epic: json['epic'] as String?,
        dependsOn: (json['depends_on'] as List<dynamic>? ?? const [])
            .map((e) => e.toString())
            .toList(),
        labels: (json['labels'] as List<dynamic>? ?? const [])
            .map((e) => e.toString())
            .toList(),
        contentBlake3Hex: json['content_blake3_hex'] as String? ?? '',
      );
}

class PlanListResp {
  const PlanListResp({
    this.items = const [],
    this.diagnostics = const [],
  });

  final List<PlanListItem> items;
  final List<dynamic> diagnostics;

  factory PlanListResp.fromJson(Map<String, dynamic> json) => PlanListResp(
        items: (json['items'] as List<dynamic>? ?? const [])
            .whereType<Map<String, dynamic>>()
            .map(PlanListItem.fromJson)
            .toList(),
        diagnostics: json['diagnostics'] as List<dynamic>? ?? const [],
      );
}

class PlanMutationResp {
  const PlanMutationResp({
    required this.item,
    this.diagnostics = const [],
    this.readmeSynced = false,
  });

  final PlanListItem item;
  final List<dynamic> diagnostics;
  final bool readmeSynced;

  factory PlanMutationResp.fromJson(Map<String, dynamic> json) => PlanMutationResp(
        item: PlanListItem.fromJson(
          Map<String, dynamic>.from(json['item'] as Map? ?? const {}),
        ),
        diagnostics: json['diagnostics'] as List<dynamic>? ?? const [],
        readmeSynced: json['readme_synced'] as bool? ?? false,
      );
}

class SwarmPushEvent {
  const SwarmPushEvent({
    required this.seq,
    required this.kind,
    required this.taskKey,
    this.waveIndex = 0,
    this.generation = 0,
    this.attempt = 0,
    required this.status,
    this.exitCode,
    this.summary = '',
    this.timestampNs = 0,
  });

  final int seq;
  final String kind;
  final String taskKey;
  final int waveIndex;
  final int generation;
  final int attempt;
  final String status;
  final int? exitCode;
  final String summary;
  final int timestampNs;

  bool get isPlanEvent => kind.startsWith('plan_');

  factory SwarmPushEvent.fromJson(Map<String, dynamic> json) => SwarmPushEvent(
        seq: (json['seq'] as num?)?.toInt() ?? 0,
        kind: json['kind'] as String? ?? '',
        taskKey: json['task_key'] as String? ?? '',
        waveIndex: (json['wave_index'] as num?)?.toInt() ?? 0,
        generation: (json['generation'] as num?)?.toInt() ?? 0,
        attempt: (json['attempt'] as num?)?.toInt() ?? 0,
        status: json['status'] as String? ?? '',
        exitCode: (json['exit_code'] as num?)?.toInt(),
        summary: json['summary'] as String? ?? '',
        timestampNs: (json['timestamp_ns'] as num?)?.toInt() ?? 0,
      );
}

class GatewaySnapshot {
  const GatewaySnapshot({
    this.worktrees = const [],
    this.runs = const [],
    this.sessions = const [],
    this.approvals = const [],
    this.planItems = const [],
    this.planMermaid = '',
    this.swarmEvents = const [],
  });

  final List<WorktreeRecord> worktrees;
  final List<RunRecord> runs;
  final List<LiveSessionInfo> sessions;
  final List<PendingApprovalRecord> approvals;
  final List<PlanListItem> planItems;
  final String planMermaid;
  final List<SwarmPushEvent> swarmEvents;

  int get pendingApprovalCount =>
      approvals.where((a) => a.status == 'pending').length;

  /// Parses the live SSE Mermaid flowchart into a layered DAG, or returns null when empty.
  PlanDagGraph? parsePlanDag() {
    if (planMermaid.trim().isEmpty) return null;
    return PlanGraphResp(mermaid: planMermaid, markdown: '').parseDag();
  }

  factory GatewaySnapshot.fromJson(Map<String, dynamic> json) => GatewaySnapshot(
        worktrees: (json['worktrees'] as List<dynamic>? ?? const [])
            .whereType<Map<String, dynamic>>()
            .map(WorktreeRecord.fromJson)
            .toList(),
        runs: (json['runs'] as List<dynamic>? ?? const [])
            .whereType<Map<String, dynamic>>()
            .map(RunRecord.fromJson)
            .toList(),
        sessions: (json['sessions'] as List<dynamic>? ?? const [])
            .whereType<Map<String, dynamic>>()
            .map(LiveSessionInfo.fromJson)
            .toList(),
        approvals: (json['approvals'] as List<dynamic>? ?? const [])
            .whereType<Map<String, dynamic>>()
            .map(PendingApprovalRecord.fromJson)
            .toList(),
        planItems: (json['plan_items'] as List<dynamic>? ?? const [])
            .whereType<Map<String, dynamic>>()
            .map(PlanListItem.fromJson)
            .toList(),
        planMermaid: json['plan_mermaid'] as String? ?? '',
        swarmEvents: (json['swarm_events'] as List<dynamic>? ?? const [])
            .whereType<Map<String, dynamic>>()
            .map(SwarmPushEvent.fromJson)
            .toList(),
      );
}
