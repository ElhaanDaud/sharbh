import 'dart:async';
import 'dart:convert';

import 'package:http/http.dart' as http;
import 'package:web_socket_channel/web_socket_channel.dart';

import 'models.dart';

/// Live handle wrapping an authenticated WebSocket PTY stream.
class TerminalSocket {
  TerminalSocket(this._channel);

  final WebSocketChannel _channel;

  Stream<String> get output => _channel.stream.map((event) => event.toString());

  void sendInput(String data) {
    _channel.sink.add(data);
  }

  void sendResize(int cols, int rows) {
    _channel.sink.add(jsonEncode({'type': 'resize', 'cols': cols, 'rows': rows}));
  }

  Future<void> close() => _channel.sink.close();
}

/// Authenticated REST, SSE, and WebSocket client for `srx-relay gateway`.
class GatewayClient {
  GatewayClient({
    required this.baseUrl,
    required this.token,
    this.tvKiosk = false,
    http.Client? httpClient,
  }) : _http = httpClient ?? http.Client();

  String baseUrl;
  String token;
  bool tvKiosk;
  final http.Client _http;

  String get _cleanBase =>
      baseUrl.endsWith('/') ? baseUrl.substring(0, baseUrl.length - 1) : baseUrl;

  Map<String, String> get _authHeaders => {
        'Content-Type': 'application/json',
        if (token.isNotEmpty) 'Authorization': 'Bearer $token',
      };

  void _ensureWritable() {
    if (tvKiosk) {
      throw StateError('TV kiosk mode is read-only');
    }
  }

  Uri _uri(String path, [Map<String, String>? query]) =>
      Uri.parse('$_cleanBase$path').replace(queryParameters: query);

  Future<dynamic> _getJson(String path, {Map<String, String>? query, bool auth = true}) async {
    final resp = await _http.get(
      _uri(path, query),
      headers: auth ? _authHeaders : const {},
    );
    if (resp.statusCode < 200 || resp.statusCode >= 300) {
      throw StateError('GET $path failed (${resp.statusCode}): ${resp.body}');
    }
    return jsonDecode(resp.body);
  }

  Future<dynamic> _postJson(String path, Map<String, dynamic> body) async {
    _ensureWritable();
    final resp = await _http.post(
      _uri(path),
      headers: _authHeaders,
      body: jsonEncode(body),
    );
    if (resp.statusCode < 200 || resp.statusCode >= 300) {
      throw StateError('POST $path failed (${resp.statusCode}): ${resp.body}');
    }
    return jsonDecode(resp.body);
  }

  Future<Map<String, dynamic>> health() async =>
      Map<String, dynamic>.from(await _getJson('/api/v1/health', auth: false) as Map);

  Future<Map<String, dynamic>> status() async =>
      Map<String, dynamic>.from(await _getJson('/api/v1/status') as Map);

  Future<List<WorktreeRecord>> listWorktrees() async {
    final data = await _getJson('/api/v1/worktrees') as List<dynamic>;
    return data.whereType<Map<String, dynamic>>().map(WorktreeRecord.fromJson).toList();
  }

  Future<WorktreeRecord> createWorktree(String slug, {String? branch, String? baseRef}) async {
    final data = await _postJson('/api/v1/worktrees', {
      'slug': slug,
      if (branch != null) 'branch': branch,
      if (baseRef != null) 'base_ref': baseRef,
      'cow_seed': false,
    });
    return WorktreeRecord.fromJson(Map<String, dynamic>.from(data as Map));
  }

  Future<WorktreeRecord> updateWorktreeCard(String id, String cardState) async {
    final data = await _postJson('/api/v1/worktrees/card', {
      'id': id,
      'card_state': cardState,
    });
    return WorktreeRecord.fromJson(Map<String, dynamic>.from(data as Map));
  }

  Future<void> removeWorktree(String id, {bool force = false}) async {
    await _postJson('/api/v1/worktrees/remove', {'id': id, 'force': force});
  }

  /// Reads the live sanitized Mermaid `plan/` dependency graph (allowed in TV kiosk mode).
  Future<PlanGraphResp> planGraph() async {
    final data = await _getJson('/api/v1/plan/graph') as Map<dynamic, dynamic>;
    return PlanGraphResp.fromJson(Map<String, dynamic>.from(data));
  }

  /// Lists structured `plan/tasks/*.md` items (allowed in TV kiosk mode).
  Future<PlanListResp> listPlanItems() async {
    final data = await _getJson('/api/v1/plan/items') as Map<dynamic, dynamic>;
    return PlanListResp.fromJson(Map<String, dynamic>.from(data));
  }

  /// Creates one new `plan/tasks/<key>.md` task via `POST /api/v1/plan/mutate`.
  Future<PlanMutationResp> createPlanTask(
    String key,
    String title, {
    String? priority,
    List<String> dependsOn = const [],
  }) async {
    final data = await _postJson('/api/v1/plan/mutate', {
      'op': 'create_task',
      'key': key,
      'title': title,
      if (priority != null) 'priority': priority,
      if (dependsOn.isNotEmpty) 'depends_on': dependsOn,
    });
    return PlanMutationResp.fromJson(Map<String, dynamic>.from(data as Map));
  }

  /// Transitions one plan task to a canonical status slug via `POST /api/v1/plan/mutate`.
  Future<PlanMutationResp> setPlanTaskStatus(
    String key,
    String status, {
    String? expectedBlake3Hex,
  }) async {
    final data = await _postJson('/api/v1/plan/mutate', {
      'op': 'set_status',
      'key': key,
      'status': status,
      if (expectedBlake3Hex != null) 'expected_blake3_hex': expectedBlake3Hex,
    });
    return PlanMutationResp.fromJson(Map<String, dynamic>.from(data as Map));
  }

  /// Adds one dependency edge (`blockerKey -> key`) via `POST /api/v1/plan/mutate`.
  Future<PlanMutationResp> addPlanDependency(
    String key,
    String blockerKey, {
    String? expectedBlake3Hex,
  }) async {
    final data = await _postJson('/api/v1/plan/mutate', {
      'op': 'add_dep',
      'key': key,
      'blocker_key': blockerKey,
      if (expectedBlake3Hex != null) 'expected_blake3_hex': expectedBlake3Hex,
    });
    return PlanMutationResp.fromJson(Map<String, dynamic>.from(data as Map));
  }

  /// Removes one dependency edge (`blockerKey -> key`) via `POST /api/v1/plan/mutate`.
  Future<PlanMutationResp> removePlanDependency(
    String key,
    String blockerKey, {
    String? expectedBlake3Hex,
  }) async {
    final data = await _postJson('/api/v1/plan/mutate', {
      'op': 'remove_dep',
      'key': key,
      'blocker_key': blockerKey,
      if (expectedBlake3Hex != null) 'expected_blake3_hex': expectedBlake3Hex,
    });
    return PlanMutationResp.fromJson(Map<String, dynamic>.from(data as Map));
  }

  /// Reads a bounded unified Git diff for one worktree (allowed in TV kiosk mode).
  Future<WorktreeDiffResp> worktreeDiff(String id, {bool cached = false}) async {
    final resp = await _http.post(
      _uri('/api/v1/worktrees/diff'),
      headers: _authHeaders,
      body: jsonEncode({'id': id, 'cached': cached}),
    );
    if (resp.statusCode < 200 || resp.statusCode >= 300) {
      throw StateError(
        'POST /api/v1/worktrees/diff failed (${resp.statusCode}): ${resp.body}',
      );
    }
    return WorktreeDiffResp.fromJson(
      Map<String, dynamic>.from(jsonDecode(resp.body) as Map),
    );
  }

  Future<List<RunRecord>> listRuns() async {
    final data = await _getJson('/api/v1/runs') as List<dynamic>;
    return data.whereType<Map<String, dynamic>>().map(RunRecord.fromJson).toList();
  }

  Future<RunRecord> createRun(
    String name, {
    String? worktreeId,
    int maxDepth = 4,
  }) async {
    final data = await _postJson('/api/v1/runs', {
      'name': name,
      if (worktreeId != null) 'worktree_id': worktreeId,
      'max_depth': maxDepth,
    });
    return RunRecord.fromJson(Map<String, dynamic>.from(data as Map));
  }

  Future<RunRecord> updateRun(String runId, String status) async {
    final data = await _postJson('/api/v1/runs/update', {
      'run_id': runId,
      'status': status,
    });
    return RunRecord.fromJson(Map<String, dynamic>.from(data as Map));
  }

  Future<List<TaskRecord>> listTasks(String runId) async {
    final data = await _getJson('/api/v1/tasks', query: {'run_id': runId}) as List<dynamic>;
    return data.whereType<Map<String, dynamic>>().map(TaskRecord.fromJson).toList();
  }

  Future<TaskRecord> createTask(String runId, String title, {String spec = ''}) async {
    final data = await _postJson('/api/v1/tasks', {
      'run_id': runId,
      'title': title,
      'spec': spec,
      'depends_on': <String>[],
    });
    return TaskRecord.fromJson(Map<String, dynamic>.from(data as Map));
  }

  Future<TaskRecord> updateTask(String taskId, String status, {String? note}) async {
    final data = await _postJson('/api/v1/tasks/update', {
      'task_id': taskId,
      'status': status,
      if (note != null) 'note': note,
    });
    return TaskRecord.fromJson(Map<String, dynamic>.from(data as Map));
  }

  Future<Map<String, dynamic>> startWorker(String runId, String taskId, String agent) async =>
      Map<String, dynamic>.from(await _postJson('/api/v1/workers/start', {
        'run_id': runId,
        'task_id': taskId,
        'agent': agent,
        'command': <String>[],
        'parent_depth': 0,
      }) as Map);

  Future<Map<String, dynamic>> finishWorker(
    String taskId,
    String dispatchId,
    String outcome,
    String summary,
  ) async =>
      Map<String, dynamic>.from(await _postJson('/api/v1/workers/done', {
        'task_id': taskId,
        'dispatch_id': dispatchId,
        'outcome': outcome,
        'summary': summary,
      }) as Map);

  Future<void> sendInbox(String runId, String sender, String recipient, String body) async {
    await _postJson('/api/v1/inbox/send', {
      'run_id': runId,
      'sender': sender,
      'recipient': recipient,
      'body': body,
    });
  }

  Future<List<dynamic>> checkInbox(String runId, String recipient, {bool markRead = false}) async {
    final resp = await _http.post(
      _uri('/api/v1/inbox/check'),
      headers: _authHeaders,
      body: jsonEncode({
        'run_id': runId,
        'recipient': recipient,
        'mark_read': markRead,
      }),
    );
    if (resp.statusCode < 200 || resp.statusCode >= 300) {
      throw StateError('POST /api/v1/inbox/check failed (${resp.statusCode}): ${resp.body}');
    }
    return jsonDecode(resp.body) as List<dynamic>;
  }

  Future<List<GateRecord>> listGates(String runId) async {
    final data = await _getJson('/api/v1/gates', query: {'run_id': runId}) as List<dynamic>;
    return data.whereType<Map<String, dynamic>>().map(GateRecord.fromJson).toList();
  }

  Future<GateRecord> createGate(String runId, String question, List<String> options) async {
    final data = await _postJson('/api/v1/gates', {
      'run_id': runId,
      'question': question,
      'options': options,
    });
    return GateRecord.fromJson(Map<String, dynamic>.from(data as Map));
  }

  Future<Map<String, dynamic>> resolveGate(String gateId, String actor, String decision) async =>
      Map<String, dynamic>.from(await _postJson('/api/v1/gates/resolve', {
        'gate_id': gateId,
        'actor': actor,
        'decision': decision,
      }) as Map);

  Future<List<LiveSessionInfo>> listSessions() async {
    final data = await _getJson('/api/v1/sessions') as List<dynamic>;
    return data.whereType<Map<String, dynamic>>().map(LiveSessionInfo.fromJson).toList();
  }

  Future<LiveSessionInfo> spawnSession({String? worktreeId, String? program}) async {
    final data = await _postJson('/api/v1/sessions', {
      if (worktreeId != null) 'worktree_id': worktreeId,
      if (program != null) 'program': program,
      'args': <String>[],
      'cols': 100,
      'rows': 30,
    });
    return LiveSessionInfo.fromJson(Map<String, dynamic>.from(data as Map));
  }

  Future<void> writeSession(String sessionId, String dataUtf8) async {
    await _postJson('/api/v1/sessions/write', {
      'session_id': sessionId,
      'data_utf8': dataUtf8,
    });
  }

  Future<Map<String, dynamic>> readSession(String sessionId, {int afterSeq = 0}) async {
    final resp = await _http.post(
      _uri('/api/v1/sessions/read'),
      headers: _authHeaders,
      body: jsonEncode({'session_id': sessionId, 'after_seq': afterSeq}),
    );
    if (resp.statusCode < 200 || resp.statusCode >= 300) {
      throw StateError('POST /api/v1/sessions/read failed (${resp.statusCode})');
    }
    return Map<String, dynamic>.from(jsonDecode(resp.body) as Map);
  }

  Future<void> resizeSession(String sessionId, int cols, int rows) async {
    await _postJson('/api/v1/sessions/resize', {
      'session_id': sessionId,
      'cols': cols,
      'rows': rows,
    });
  }

  Future<void> killSession(String sessionId) async {
    await _postJson('/api/v1/sessions/kill', {'session_id': sessionId});
  }

  Future<List<PendingApprovalRecord>> listApprovals() async {
    final data = await _getJson('/api/v1/approvals') as List<dynamic>;
    return data.whereType<Map<String, dynamic>>().map(PendingApprovalRecord.fromJson).toList();
  }

  Future<PendingApprovalRecord> decideApproval(
    String approvalId, {
    required bool allow,
    String actor = 'flutter-operator',
  }) async {
    final data = await _postJson('/api/v1/approvals/decide', {
      'approval_id': approvalId,
      'allow': allow,
      'actor': actor,
    });
    return PendingApprovalRecord.fromJson(Map<String, dynamic>.from(data as Map));
  }

  Future<List<PairedDeviceRecord>> listPairs() async {
    final data = await _getJson('/api/v1/pairs') as List<dynamic>;
    return data.whereType<Map<String, dynamic>>().map(PairedDeviceRecord.fromJson).toList();
  }

  Future<PairedDeviceRecord> createPair(String surface, {int ttlSecs = 120}) async {
    final data = await _postJson('/api/v1/pairs', {
      'surface': surface,
      'ttl_secs': ttlSecs,
    });
    return PairedDeviceRecord.fromJson(Map<String, dynamic>.from(data as Map));
  }

  Future<void> revokePair(String deviceId) async {
    await _postJson('/api/v1/pairs/revoke', {'device_id': deviceId});
  }

  /// Parses one raw SSE block into a [GatewaySnapshot] when `event: snapshot`.
  static GatewaySnapshot? parseSseSnapshotBlock(String block) {
    String? eventName;
    final dataLines = <String>[];
    for (final rawLine in block.split('\n')) {
      final line = rawLine.trimRight();
      if (line.startsWith('event:')) {
        eventName = line.substring(6).trim();
      } else if (line.startsWith('data:')) {
        dataLines.add(line.substring(5).trim());
      }
    }
    if (eventName != 'snapshot' || dataLines.isEmpty) {
      return null;
    }
    final decoded = jsonDecode(dataLines.join('\n'));
    if (decoded is Map<String, dynamic>) {
      return GatewaySnapshot.fromJson(decoded);
    }
    return null;
  }

  /// Parses one raw SSE block into a [SwarmPushEvent] when `event: swarm`.
  static SwarmPushEvent? parseSseSwarmEventBlock(String block) {
    String? eventName;
    final dataLines = <String>[];
    for (final rawLine in block.split('\n')) {
      final line = rawLine.trimRight();
      if (line.startsWith('event:')) {
        eventName = line.substring(6).trim();
      } else if (line.startsWith('data:')) {
        dataLines.add(line.substring(5).trim());
      }
    }
    if (eventName != 'swarm' || dataLines.isEmpty) {
      return null;
    }
    final decoded = jsonDecode(dataLines.join('\n'));
    if (decoded is Map<String, dynamic>) {
      return SwarmPushEvent.fromJson(decoded);
    }
    return null;
  }

  /// Streams live daemon snapshots from `/api/v1/events/sse`.
  Stream<GatewaySnapshot> connectSse() async* {
    final request = http.Request(
      'GET',
      _uri('/api/v1/events/sse', {if (token.isNotEmpty) 'token': token}),
    );
    final response = await _http.send(request);
    if (response.statusCode != 200) {
      throw StateError('SSE connect failed (${response.statusCode})');
    }
    final buffer = StringBuffer();
    await for (final chunk in response.stream.transform(utf8.decoder)) {
      buffer.write(chunk);
      var raw = buffer.toString();
      while (true) {
        final sep = raw.indexOf('\n\n');
        if (sep < 0) break;
        final block = raw.substring(0, sep);
        raw = raw.substring(sep + 2);
        final snap = parseSseSnapshotBlock(block);
        if (snap != null) {
          yield snap;
        }
      }
      buffer
        ..clear()
        ..write(raw);
    }
  }

  /// Opens a bidirectional RFC 6455 WebSocket stream to one live PTY session.
  TerminalSocket connectTerminalWs(String sessionId) {
    final wsBase = _cleanBase.replaceFirst('https://', 'wss://').replaceFirst('http://', 'ws://');
    final uri = Uri.parse('$wsBase/api/v1/sessions/ws').replace(queryParameters: {
      'id': sessionId,
      if (token.isNotEmpty) 'token': token,
    });
    return TerminalSocket(WebSocketChannel.connect(uri));
  }

  void dispose() {
    _http.close();
  }
}
