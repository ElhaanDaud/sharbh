import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:srx_app/net/gateway.dart';
import 'package:srx_app/net/models.dart';
import 'package:srx_app/platform/channels.dart';
import 'package:srx_app/theme/tokens.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  test('GatewaySnapshot decodes worktrees, runs, sessions, and pending approvals', () {
    final snap = GatewaySnapshot.fromJson({
      'worktrees': [
        {
          'id': 'wt-1',
          'slug': 'alpha',
          'branch': 'task/alpha',
          'path': '/tmp/alpha',
          'base_ref': 'HEAD',
          'card_state': 'in-progress',
        },
      ],
      'runs': [
        {
          'id': 'run-1',
          'name': 'wave-1',
          'max_depth': 4,
          'status': 'active',
        },
      ],
      'sessions': [
        {
          'session_id': 's-1',
          'program': '/bin/sh',
          'cwd': '/tmp',
          'pid': 123,
          'cols': 100,
          'rows': 30,
          'alive': true,
        },
      ],
      'approvals': [
        {
          'id': 'ap-1',
          'title': 'Approve test',
          'scope': 'exec',
          'status': 'pending',
        },
      ],
    });
    expect(snap.worktrees.single.slug, 'alpha');
    expect(snap.runs.single.status, 'active');
    expect(snap.sessions.single.pid, 123);
    expect(snap.pendingApprovalCount, 1);
  });

  test('parseSseSnapshotBlock handles snapshot and ignores heartbeat', () {
    expect(
      GatewayClient.parseSseSnapshotBlock('event: heartbeat\ndata: {}'),
      isNull,
    );
    final snap = GatewayClient.parseSseSnapshotBlock(
      'event: snapshot\ndata: {"worktrees":[],"sessions":[],"approvals":[]}',
    );
    expect(snap, isNotNull);
    expect(snap!.worktrees, isEmpty);
  });

  test('TV kiosk mode rejects mutating gateway calls', () async {
    final mock = MockClient((req) async {
      if (req.url.path == '/api/v1/worktrees/diff') {
        return http.Response(
          jsonEncode({
            'worktree_id': 'wt-1',
            'diff_utf8': '@@ -1 +1 @@\n+ok\n',
            'truncated': false,
          }),
          200,
        );
      }
      return http.Response('{}', 500);
    });
    final client = GatewayClient(
      baseUrl: 'http://127.0.0.1:7840',
      token: 'tok',
      tvKiosk: true,
      httpClient: mock,
    );
    expect(() => client.createWorktree('blocked'), throwsStateError);
    expect(() => client.removeWorktree('wt-1'), throwsStateError);
    expect(() => client.updateRun('run-1', 'stopped'), throwsStateError);
    expect(
      () => client.decideApproval('ap-1', allow: true),
      throwsStateError,
    );
    expect(() => client.createPair('tv'), throwsStateError);

    final diff = await client.worktreeDiff('wt-1');
    expect(diff.diffUtf8, contains('+ok'));
    expect(diff.truncated, isFalse);
  });

  test('GatewayClient contract matches srxd worktree, run update, and diff JSON', () async {
    final recorded = <String, Map<String, dynamic>>{};
    final mock = MockClient((req) async {
      final decoded = req.body.isEmpty
          ? <String, dynamic>{}
          : Map<String, dynamic>.from(jsonDecode(req.body) as Map);
      recorded['${req.method} ${req.url.path}'] = decoded;
      return switch ('${req.method} ${req.url.path}') {
        'POST /api/v1/worktrees' => http.Response(
            jsonEncode({
              'id': 'wt-9',
              'slug': decoded['slug'],
              'branch': 'task/demo',
              'path': '/tmp/wt-9',
              'base_ref': 'HEAD',
              'card_state': 'todo',
            }),
            200,
          ),
        'POST /api/v1/worktrees/card' => http.Response(
            jsonEncode({
              'id': decoded['id'],
              'slug': 'demo',
              'branch': 'task/demo',
              'path': '/tmp/wt-9',
              'base_ref': 'HEAD',
              'card_state': decoded['card_state'],
            }),
            200,
          ),
        'POST /api/v1/worktrees/remove' => http.Response(
            jsonEncode({'removed': true}),
            200,
          ),
        'POST /api/v1/runs' => http.Response(
            jsonEncode({
              'id': 'run-9',
              'name': decoded['name'],
              'max_depth': decoded['max_depth'],
              'status': 'active',
            }),
            200,
          ),
        'POST /api/v1/runs/update' => http.Response(
            jsonEncode({
              'id': decoded['run_id'],
              'name': 'wave-9',
              'max_depth': 4,
              'status': decoded['status'],
            }),
            200,
          ),
        'POST /api/v1/worktrees/diff' => http.Response(
            jsonEncode({
              'worktree_id': decoded['id'],
              'diff_utf8': '@@ -1 +1 @@\n+line\n',
              'truncated': false,
            }),
            200,
          ),
        _ => http.Response('{"error":"not found"}', 404),
      };
    });

    final client = GatewayClient(
      baseUrl: 'http://127.0.0.1:7840',
      token: 'tok',
      httpClient: mock,
    );
    final wt = await client.createWorktree('demo');
    expect(wt.id, 'wt-9');
    final moved = await client.updateWorktreeCard(wt.id, 'in-review');
    expect(moved.cardState, 'in-review');
    final run = await client.createRun('wave-9', worktreeId: wt.id);
    expect(run.status, 'active');
    expect(recorded['POST /api/v1/runs']?['worktree_id'], wt.id);
    final stopped = await client.updateRun(run.id, 'stopped');
    expect(stopped.status, 'stopped');
    expect(recorded['POST /api/v1/runs/update']?['run_id'], run.id);
    expect(recorded['POST /api/v1/runs/update']?['status'], 'stopped');
    final diff = await client.worktreeDiff(wt.id, cached: true);
    expect(diff.worktreeId, wt.id);
    expect(diff.diffUtf8, contains('+line'));
    expect(recorded['POST /api/v1/worktrees/diff']?['cached'], isTrue);
    await client.removeWorktree(wt.id, force: true);
    expect(recorded['POST /api/v1/worktrees/remove']?['force'], isTrue);
  });

  test('all 22 schema v2 Sharbh theme slugs and legacy aliases resolve cleanly', () {
    const slugs = [
      'sharbh-dark',
      'sharbh-light',
      'patra-dark',
      'patra-light',
      'sandhya-dark',
      'sandhya-light',
      'shunya-dark',
      'shunya-light',
      'sutra-dark',
      'sutra-light',
      'aranya-dark',
      'aranya-light',
      'nalanda-dark',
      'nalanda-light',
      'yantra-dark',
      'yantra-light',
      'shulni-dark',
      'shulni-light',
      'prangri-dark',
      'prangri-light',
      'hc-dark',
      'hc-light',
    ];
    for (final slug in slugs) {
      final id = SrxThemeId.fromSlug(slug);
      expect(id.slug, slug);
      expect(SrxPalette.buildTheme(id, cvdSafe: false).useMaterial3, isTrue);
      expect(SrxPalette.buildTheme(id, cvdSafe: true).useMaterial3, isTrue);
    }
    expect(SrxThemeId.fromSlug('dark'), SrxThemeId.sharbhDark);
    expect(SrxThemeId.fromSlug('light'), SrxThemeId.sharbhLight);
    expect(SrxThemeId.fromSlug('parchment'), SrxThemeId.patraLight);
    expect(SrxThemeId.fromSlug('twilight'), SrxThemeId.sandhyaDark);
    expect(SrxThemeId.fromSlug('oled'), SrxThemeId.shunyaDark);
  });

  test('SrxKeystoreChannel falls back safely when native plugin is missing', () async {
    final keystore = SrxKeystoreChannel();
    await keystore.storeToken('gateway', 'tok-123');
    expect(await keystore.readToken('gateway'), 'tok-123');
    await keystore.deleteToken('gateway');
    expect(await keystore.readToken('gateway'), isNull);
  });

  test('PlanGraphResp contract allows TV kiosk and parses layered DAG safely', () async {
    final mock = MockClient((req) async {
      if (req.method == 'GET' && req.url.path == '/api/v1/plan/graph') {
        return http.Response(
          jsonEncode({
            'mermaid': 'flowchart TD\n'
                '  n_a["[DONE] Alpha"]\n'
                '  n_b["[IN-PROGRESS] Beta"]\n'
                '  n_c["[TODO] Gamma"]\n'
                '  n_a --> n_b\n'
                '  n_b --> n_c\n'
                '  click n_a "javascript:alert(1)"\n'
                '  <script>alert(1)</script>\n',
            'markdown': '```mermaid\nflowchart TD\n  n_a --> n_b\n```',
          }),
          200,
        );
      }
      return http.Response('{}', 404);
    });
    final kiosk = GatewayClient(
      baseUrl: 'http://127.0.0.1:7840',
      token: 'tok',
      tvKiosk: true,
      httpClient: mock,
    );
    final resp = await kiosk.planGraph();
    final dag = resp.parseDag();
    expect(dag.nodes.length, 3);
    expect(dag.edges.length, 2);
    expect(dag.cycleEdges, 0);
    expect(dag.nodes[0].status, 'done');
    expect(dag.nodes[0].layer, 0);
    expect(dag.nodes[1].status, 'in-progress');
    expect(dag.nodes[1].layer, 1);
    expect(dag.nodes[2].layer, 2);
    expect(dag.sanitizedMermaid, isNot(contains('javascript:')));
    expect(dag.sanitizedMermaid, isNot(contains('<script')));

    const cyclic = PlanGraphResp(
      mermaid: 'flowchart TD\n  a["[TODO] A"] --> b["[TODO] B"]\n  b --> a\n',
      markdown: '',
    );
    final cyclicDag = cyclic.parseDag();
    expect(cyclicDag.cycleEdges, greaterThanOrEqualTo(1));
    expect(cyclicDag.edges.any((e) => e.cycleConflict), isTrue);
  });

  test('Plan list and mutate contract allows kiosk read and blocks kiosk writes', () async {
    final recorded = <String, Map<String, dynamic>>{};
    final mock = MockClient((req) async {
      final decoded = req.body.isEmpty
          ? <String, dynamic>{}
          : Map<String, dynamic>.from(jsonDecode(req.body) as Map);
      recorded['${req.method} ${req.url.path}:${decoded['op'] ?? ''}'] = decoded;
      return switch ('${req.method} ${req.url.path}') {
        'GET /api/v1/plan/items' => http.Response(
            jsonEncode({
              'items': [
                {
                  'key': 't-alpha',
                  'kind': 'task',
                  'title': 'Alpha',
                  'status': 'done',
                  'priority': 'p0',
                  'depends_on': [],
                  'labels': [],
                  'content_blake3_hex': '1' * 64,
                },
              ],
              'diagnostics': [],
            }),
            200,
          ),
        'POST /api/v1/plan/mutate' => http.Response(
            jsonEncode({
              'item': {
                'key': decoded['key'] ?? 't-new',
                'kind': 'task',
                'title': decoded['title'] ?? 'Task',
                'status': decoded['status'] ?? 'todo',
                'priority': decoded['priority'] ?? 'p2',
                'depends_on': decoded['op'] == 'add_dep'
                    ? [decoded['blocker_key']]
                    : [],
                'labels': [],
                'content_blake3_hex': '2' * 64,
              },
              'diagnostics': [],
              'readme_synced': true,
            }),
            200,
          ),
        _ => http.Response('{}', 404),
      };
    });

    final kiosk = GatewayClient(
      baseUrl: 'http://127.0.0.1:7840',
      token: 'tok',
      tvKiosk: true,
      httpClient: mock,
    );
    final kioskList = await kiosk.listPlanItems();
    expect(kioskList.items.single.key, 't-alpha');
    expect(() => kiosk.createPlanTask('t-x', 'Blocked'), throwsStateError);
    expect(() => kiosk.setPlanTaskStatus('t-alpha', 'todo'), throwsStateError);
    expect(() => kiosk.addPlanDependency('t-b', 't-alpha'), throwsStateError);
    expect(() => kiosk.removePlanDependency('t-b', 't-alpha'), throwsStateError);

    final client = GatewayClient(
      baseUrl: 'http://127.0.0.1:7840',
      token: 'tok',
      httpClient: mock,
    );
    final created = await client.createPlanTask('t-beta', 'Beta', priority: 'p1');
    expect(created.item.key, 't-beta');
    expect(created.readmeSynced, isTrue);
    final moved = await client.setPlanTaskStatus('t-beta', 'in_progress');
    expect(moved.item.status, 'in_progress');
    final added = await client.addPlanDependency('t-beta', 't-alpha');
    expect(added.item.dependsOn, ['t-alpha']);
    final removed = await client.removePlanDependency('t-beta', 't-alpha');
    expect(removed.item.dependsOn, isEmpty);
    expect(recorded['POST /api/v1/plan/mutate:set_status']?['status'], 'in_progress');
  });

  test('GatewaySnapshot and SSE parser decode live plan items, mermaid DAG, and swarm events', () {
    final payload = {
      'worktrees': [],
      'runs': [],
      'sessions': [],
      'approvals': [],
      'plan_items': [
        {
          'key': 't-alpha',
          'kind': 'task',
          'title': 'Alpha',
          'status': 'done',
          'priority': 'p0',
          'depends_on': [],
          'labels': [],
          'content_blake3_hex': 'a' * 64,
        },
        {
          'key': 't-beta',
          'kind': 'task',
          'title': 'Beta',
          'status': 'in_progress',
          'priority': 'p1',
          'depends_on': ['t-alpha'],
          'labels': [],
          'content_blake3_hex': 'b' * 64,
        },
      ],
      'plan_mermaid':
          'flowchart TD\n  n_t_alpha["[DONE] Alpha"]\n  n_t_beta["[IN_PROGRESS] Beta"]\n  n_t_alpha --> n_t_beta\n',
      'swarm_events': [
        {
          'seq': 1,
          'run_id': List.filled(16, 0),
          'kind': 'plan_status_changed',
          'task_key': 't-beta',
          'wave_index': 0,
          'generation': 0,
          'attempt': 0,
          'status': 'in_progress',
          'summary': 'Set t-beta status to in_progress',
          'timestamp_ns': 10,
        },
      ],
    };
    final snap = GatewaySnapshot.fromJson(payload);
    expect(snap.planItems.length, 2);
    expect(snap.swarmEvents.single.isPlanEvent, isTrue);
    final dag = snap.parsePlanDag();
    expect(dag, isNotNull);
    expect(dag!.nodes.length, 2);
    expect(dag.edges.length, 1);

    final sseSnap = GatewayClient.parseSseSnapshotBlock(
      'event: snapshot\ndata: ${jsonEncode(payload)}',
    );
    expect(sseSnap, isNotNull);
    expect(sseSnap!.planItems.length, 2);
    expect(sseSnap.swarmEvents.single.kind, 'plan_status_changed');

    expect(
      GatewayClient.parseSseSwarmEventBlock(
        'event: snapshot\ndata: ${jsonEncode(payload)}',
      ),
      isNull,
    );
    expect(
      GatewayClient.parseSseSwarmEventBlock('event: heartbeat\ndata: {}'),
      isNull,
    );
    final planEv = GatewayClient.parseSseSwarmEventBlock(
      'event: swarm\ndata: ${jsonEncode({
        'seq': 2,
        'kind': 'plan_status_changed',
        'task_key': 't-beta',
        'status': 'done',
        'summary': 'Completed',
      })}',
    );
    expect(planEv, isNotNull);
    expect(planEv!.seq, 2);
    expect(planEv.isPlanEvent, isTrue);
    expect(planEv.status, 'done');

    final workEv = GatewayClient.parseSseSwarmEventBlock(
      'event: swarm\ndata: ${jsonEncode({
        'seq': 3,
        'kind': 'work_task_done',
        'task_key': 't-work',
        'status': 'passed',
      })}',
    );
    expect(workEv, isNotNull);
    expect(workEv!.isPlanEvent, isFalse);
  });
}
