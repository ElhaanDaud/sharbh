import 'package:flutter_test/flutter_test.dart';
import 'package:srx_app/net/gateway.dart';
import 'package:srx_app/net/models.dart';
import 'package:srx_app/platform/channels.dart';
import 'package:srx_app/theme/tokens.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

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
}
