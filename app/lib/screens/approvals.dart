import 'package:flutter/material.dart';

import '../net/gateway.dart';
import '../net/models.dart';

/// Pending security approvals and first-wins orchestration decision gates.
class ApprovalsScreen extends StatelessWidget {
  const ApprovalsScreen({
    super.key,
    required this.client,
    required this.approvals,
    required this.gates,
    required this.onRefresh,
  });

  final GatewayClient client;
  final List<PendingApprovalRecord> approvals;
  final List<GateRecord> gates;
  final Future<void> Function() onRefresh;

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('Approvals & Gates'),
        actions: [
          if (client.tvKiosk)
            const Padding(
              padding: EdgeInsets.only(right: 12),
              child: Chip(label: Text('Read-Only TV')),
            ),
          IconButton(
            tooltip: 'Refresh',
            onPressed: onRefresh,
            icon: const Icon(Icons.refresh),
          ),
        ],
      ),
      body: ListView(
        padding: const EdgeInsets.all(12),
        children: [
          Text('Pending Approvals (${approvals.length})',
              style: Theme.of(context).textTheme.titleMedium),
          const SizedBox(height: 8),
          if (approvals.isEmpty)
            const Text('No pending approvals.')
          else
            for (final ap in approvals)
              Card(
                child: ListTile(
                  title: Text(ap.title),
                  subtitle: Text('scope=${ap.scope} status=${ap.status}'),
                  trailing: client.tvKiosk || ap.status != 'pending'
                      ? Chip(label: Text(ap.status))
                      : Row(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            TextButton(
                              onPressed: () async {
                                await client.decideApproval(ap.id, allow: false);
                                await onRefresh();
                              },
                              child: const Text('Deny'),
                            ),
                            FilledButton(
                              onPressed: () async {
                                await client.decideApproval(ap.id, allow: true);
                                await onRefresh();
                              },
                              child: const Text('Allow'),
                            ),
                          ],
                        ),
                ),
              ),
          const SizedBox(height: 16),
          Text('Decision Gates (${gates.length})',
              style: Theme.of(context).textTheme.titleMedium),
          const SizedBox(height: 8),
          if (gates.isEmpty)
            const Text('No open decision gates.')
          else
            for (final g in gates)
              Card(
                child: Padding(
                  padding: const EdgeInsets.all(12),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(g.question,
                          style: Theme.of(context).textTheme.titleSmall),
                      const SizedBox(height: 8),
                      if (g.status == 'resolved' || client.tvKiosk)
                        Chip(label: Text(g.decision ?? g.status))
                      else
                        Wrap(
                          spacing: 8,
                          children: g.options
                              .map(
                                (opt) => OutlinedButton(
                                  onPressed: () async {
                                    await client.resolveGate(
                                        g.id, 'flutter-operator', opt);
                                    await onRefresh();
                                  },
                                  child: Text(opt),
                                ),
                              )
                              .toList(),
                        ),
                    ],
                  ),
                ),
              ),
        ],
      ),
    );
  }
}
