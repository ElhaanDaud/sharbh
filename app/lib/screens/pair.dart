import 'package:flutter/material.dart';

import '../net/gateway.dart';
import '../net/models.dart';
import '../theme/tokens.dart';

/// Gateway endpoint, pairing tickets, theme selector, and health screen.
class PairScreen extends StatefulWidget {
  const PairScreen({
    super.key,
    required this.client,
    required this.pairs,
    required this.themeId,
    required this.cvdSafe,
    required this.daemonConnected,
    required this.onConfigChanged,
    required this.onThemeChanged,
    required this.onRefresh,
  });

  final GatewayClient client;
  final List<PairedDeviceRecord> pairs;
  final SrxThemeId themeId;
  final bool cvdSafe;
  final bool daemonConnected;
  final Future<void> Function(String url, String token) onConfigChanged;
  final void Function(SrxThemeId themeId, bool cvdSafe) onThemeChanged;
  final Future<void> Function() onRefresh;

  @override
  State<PairScreen> createState() => _PairScreenState();
}

class _PairScreenState extends State<PairScreen> {
  late final TextEditingController _urlCtrl;
  late final TextEditingController _tokenCtrl;

  @override
  void initState() {
    super.initState();
    _urlCtrl = TextEditingController(text: widget.client.baseUrl);
    _tokenCtrl = TextEditingController(text: widget.client.token);
  }

  @override
  void dispose() {
    _urlCtrl.dispose();
    _tokenCtrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Pair & Settings')),
      body: ListView(
        padding: const EdgeInsets.all(12),
        children: [
          Card(
            child: ListTile(
              leading: Icon(
                widget.daemonConnected ? Icons.check_circle : Icons.error_outline,
                color: widget.daemonConnected ? Colors.green : Colors.orange,
              ),
              title: Text(widget.daemonConnected
                  ? 'Connected to srxd'
                  : 'Daemon unreachable'),
              subtitle: Text(widget.client.baseUrl),
            ),
          ),
          const SizedBox(height: 12),
          TextField(
            controller: _urlCtrl,
            decoration: const InputDecoration(
              labelText: 'Gateway URL',
              border: OutlineInputBorder(),
            ),
          ),
          const SizedBox(height: 8),
          TextField(
            controller: _tokenCtrl,
            obscureText: true,
            decoration: const InputDecoration(
              labelText: 'Bearer Token or Pairing Ticket',
              border: OutlineInputBorder(),
            ),
          ),
          const SizedBox(height: 8),
          FilledButton(
            onPressed: () =>
                widget.onConfigChanged(_urlCtrl.text.trim(), _tokenCtrl.text.trim()),
            child: const Text('Connect'),
          ),
          const Divider(height: 24),
          DropdownButtonFormField<SrxThemeId>(
            initialValue: widget.themeId,
            decoration: const InputDecoration(
              labelText: 'Theme',
              border: OutlineInputBorder(),
            ),
            items: SrxThemeId.values
                .map((t) => DropdownMenuItem(value: t, child: Text(t.slug)))
                .toList(),
            onChanged: (next) {
              if (next != null) {
                widget.onThemeChanged(next, widget.cvdSafe);
              }
            },
          ),
          SwitchListTile(
            title: const Text('CVD-Safe Signal Colors'),
            value: widget.cvdSafe,
            onChanged: (val) => widget.onThemeChanged(widget.themeId, val),
          ),
          const Divider(height: 24),
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text('Paired Devices (${widget.pairs.length})',
                  style: Theme.of(context).textTheme.titleMedium),
              if (!widget.client.tvKiosk)
                FilledButton.tonal(
                  onPressed: () async {
                    await widget.client.createPair('mobile');
                    await widget.onRefresh();
                  },
                  child: const Text('New Ticket'),
                ),
            ],
          ),
          const SizedBox(height: 8),
          for (final p in widget.pairs)
            Card(
              child: ListTile(
                title: Text('${p.surface} — ${p.ticketCode}'),
                subtitle: Text(p.revoked ? 'revoked' : 'active'),
                trailing: widget.client.tvKiosk || p.revoked
                    ? null
                    : TextButton(
                        onPressed: () async {
                          await widget.client.revokePair(p.id);
                          await widget.onRefresh();
                        },
                        child: const Text('Revoke'),
                      ),
              ),
            ),
        ],
      ),
    );
  }
}
