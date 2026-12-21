import 'dart:async';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:srx_app/net/gateway.dart';
import 'package:srx_app/net/models.dart';

void main() {
  final String gatewayUrl = Platform.environment['SRX_LIVE_GATEWAY_URL'] ??
      const String.fromEnvironment('SRX_LIVE_GATEWAY_URL', defaultValue: '');
  final String gatewayToken = Platform.environment['SRX_LIVE_GATEWAY_TOKEN'] ??
      const String.fromEnvironment('SRX_LIVE_GATEWAY_TOKEN', defaultValue: '');
  final bool hasLiveGateway =
      gatewayUrl.isNotEmpty && gatewayToken.isNotEmpty;

  test(
    'live srxd and srx-relay gateway REST, SSE, and TV kiosk E2E',
    () async {
      final client = GatewayClient(
        baseUrl: gatewayUrl,
        token: gatewayToken,
      );
      final kiosk = GatewayClient(
        baseUrl: gatewayUrl,
        token: gatewayToken,
        tvKiosk: true,
      );
      final sseController = StreamController<GatewaySnapshot>.broadcast();
      final sub = client.connectSse().listen(
            sseController.add,
            onError: sseController.addError,
          );
      try {
        final health = await client.health();
        expect(health['daemon_connected'], isTrue);

        final initialItems = await client.listPlanItems();
        final initialKeys = initialItems.items.map((e) => e.key).toList();
        expect(initialKeys, containsAll(['t-alpha', 't-beta']));

        final initialGraph = await client.planGraph();
        final initialDag = initialGraph.parseDag();
        expect(
          initialDag.edges.any(
            (e) => e.from == 'n_t_alpha' && e.to == 'n_t_beta',
          ),
          isTrue,
        );

        final firstSnap = await sseController.stream
            .firstWhere(
              (snap) =>
                  snap.planItems.any((i) => i.key == 't-alpha') &&
                  snap.planMermaid.contains('n_t_alpha --> n_t_beta'),
            )
            .timeout(const Duration(seconds: 5));
        expect(firstSnap.planItems.length, greaterThanOrEqualTo(2));

        final created = await client.createPlanTask(
          't-ci-live',
          'CI live task',
          priority: 'p1',
        );
        expect(created.item.key, 't-ci-live');

        final updated = await client.setPlanTaskStatus(
          't-ci-live',
          'in_progress',
        );
        expect(updated.item.status, 'in_progress');

        final withDep = await client.addPlanDependency('t-ci-live', 't-alpha');
        expect(withDep.item.dependsOn, contains('t-alpha'));

        final noDep = await client.removePlanDependency('t-ci-live', 't-alpha');
        expect(noDep.item.dependsOn, isEmpty);

        final liveSnap = await sseController.stream
            .firstWhere(
              (snap) =>
                  snap.planItems.any((i) => i.key == 't-ci-live') &&
                  snap.planMermaid.contains('n_t_ci_live') &&
                  snap.swarmEvents.any(
                    (e) =>
                        e.kind == 'plan_task_created' ||
                        e.kind == 'plan_status_changed',
                  ),
            )
            .timeout(const Duration(seconds: 5));
        expect(liveSnap.swarmEvents.any((e) => e.isPlanEvent), isTrue);

        final kioskGraph = await kiosk.planGraph();
        expect(kioskGraph.parseDag().nodes, isNotEmpty);
        final kioskItems = await kiosk.listPlanItems();
        expect(kioskItems.items, isNotEmpty);
        expect(
          () => kiosk.createPlanTask('t-kiosk-denied', 'Denied'),
          throwsStateError,
        );
      } finally {
        client.dispose();
        kiosk.dispose();
        await sub.cancel().timeout(
              const Duration(seconds: 2),
              onTimeout: () {},
            );
        await sseController.close();
      }
    },
    skip: hasLiveGateway
        ? false
        : 'Set SRX_LIVE_GATEWAY_URL and SRX_LIVE_GATEWAY_TOKEN to run live E2E',
  );
}
