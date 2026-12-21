import 'package:flutter_test/flutter_test.dart';
import 'package:srx_app/net/gateway.dart';
import 'package:srx_app/net/models.dart';
import 'package:srx_app/theme/tokens.dart';

void main() {
  test('GatewaySnapshot decodes worktrees, sessions, and pending approvals', () {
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
    final client = GatewayClient(
      baseUrl: 'http://127.0.0.1:7840',
      token: 'tok',
      tvKiosk: true,
    );
    expect(() => client.createWorktree('blocked'), throwsStateError);
    expect(
      () => client.decideApproval('ap-1', allow: true),
      throwsStateError,
    );
    expect(() => client.createPair('tv'), throwsStateError);
  });

  test('all 7 Sharbh theme slugs resolve cleanly', () {
    const slugs = [
      'dark',
      'light',
      'hc-dark',
      'hc-light',
      'parchment',
      'twilight',
      'oled',
    ];
    for (final slug in slugs) {
      final id = SrxThemeId.fromSlug(slug);
      expect(id.slug, slug);
      expect(SrxPalette.buildTheme(id, cvdSafe: true).useMaterial3, isTrue);
    }
  });
}
