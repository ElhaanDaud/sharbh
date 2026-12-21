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

class GatewaySnapshot {
  const GatewaySnapshot({
    this.worktrees = const [],
    this.runs = const [],
    this.sessions = const [],
    this.approvals = const [],
  });

  final List<WorktreeRecord> worktrees;
  final List<RunRecord> runs;
  final List<LiveSessionInfo> sessions;
  final List<PendingApprovalRecord> approvals;

  int get pendingApprovalCount =>
      approvals.where((a) => a.status == 'pending').length;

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
      );
}
