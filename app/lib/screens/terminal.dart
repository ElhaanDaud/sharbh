import 'dart:async';

import 'package:flutter/material.dart';

import '../net/gateway.dart';
import '../net/models.dart';

/// Live WebSocket PTY session console with mobile quick-key strip.
class TerminalScreen extends StatefulWidget {
  const TerminalScreen({
    super.key,
    required this.client,
    required this.sessions,
    required this.onRefresh,
  });

  final GatewayClient client;
  final List<LiveSessionInfo> sessions;
  final Future<void> Function() onRefresh;

  @override
  State<TerminalScreen> createState() => _TerminalScreenState();
}

class _TerminalScreenState extends State<TerminalScreen> {
  final TextEditingController _input = TextEditingController();
  final StringBuffer _scrollback = StringBuffer();
  TerminalSocket? _socket;
  StreamSubscription<String>? _sub;
  String? _selectedId;

  @override
  void dispose() {
    _disconnect();
    _input.dispose();
    super.dispose();
  }

  Future<void> _disconnect() async {
    await _sub?.cancel();
    _sub = null;
    await _socket?.close();
    _socket = null;
  }

  Future<void> _attach(String sessionId) async {
    await _disconnect();
    setState(() {
      _selectedId = sessionId;
      _scrollback.clear();
    });
    final sock = widget.client.connectTerminalWs(sessionId);
    _socket = sock;
    _sub = sock.output.listen((chunk) {
      if (!mounted) return;
      setState(() => _scrollback.write(chunk));
    });
  }

  void _send(String raw) {
    if (widget.client.tvKiosk) return;
    _socket?.sendInput(raw);
  }

  @override
  Widget build(BuildContext context) {
    final sessions = widget.sessions;
    return Scaffold(
      appBar: AppBar(
        title: const Text('Terminal'),
        actions: [
          if (!widget.client.tvKiosk)
            IconButton(
              tooltip: 'Spawn PTY',
              onPressed: () async {
                final info = await widget.client.spawnSession();
                await widget.onRefresh();
                await _attach(info.sessionId);
              },
              icon: const Icon(Icons.add_box_outlined),
            ),
          if (!widget.client.tvKiosk && _selectedId != null)
            IconButton(
              tooltip: 'Kill PTY',
              onPressed: () async {
                final id = _selectedId!;
                await _disconnect();
                await widget.client.killSession(id);
                setState(() => _selectedId = null);
                await widget.onRefresh();
              },
              icon: const Icon(Icons.stop_circle_outlined),
            ),
        ],
      ),
      body: Column(
        children: [
          SizedBox(
            height: 48,
            child: ListView(
              scrollDirection: Axis.horizontal,
              padding: const EdgeInsets.symmetric(horizontal: 8),
              children: sessions
                  .map(
                    (s) => Padding(
                      padding: const EdgeInsets.symmetric(horizontal: 4),
                      child: ChoiceChip(
                        label: Text('${s.program} (${s.pid})'),
                        selected: _selectedId == s.sessionId,
                        onSelected: (_) => _attach(s.sessionId),
                      ),
                    ),
                  )
                  .toList(),
            ),
          ),
          const Divider(height: 1),
          Expanded(
            child: SingleChildScrollView(
              padding: const EdgeInsets.all(12),
              child: SelectableText(
                _scrollback.isEmpty
                    ? 'Select or spawn a PTY session.'
                    : _scrollback.toString(),
                style: const TextStyle(fontFamily: 'monospace', fontSize: 13),
              ),
            ),
          ),
          if (!widget.client.tvKiosk) ...[
            SingleChildScrollView(
              scrollDirection: Axis.horizontal,
              padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
              child: Row(
                children: [
                  ActionChip(
                      label: const Text('Ctrl+C'),
                      onPressed: () => _send('\x03')),
                  const SizedBox(width: 6),
                  ActionChip(
                      label: const Text('Tab'), onPressed: () => _send('\t')),
                  const SizedBox(width: 6),
                  ActionChip(
                      label: const Text('Esc'),
                      onPressed: () => _send('\x1b')),
                  const SizedBox(width: 6),
                  ActionChip(
                      label: const Text('Up'),
                      onPressed: () => _send('\x1b[A')),
                  const SizedBox(width: 6),
                  ActionChip(
                      label: const Text('Down'),
                      onPressed: () => _send('\x1b[B')),
                ],
              ),
            ),
            Padding(
              padding: const EdgeInsets.all(8),
              child: Row(
                children: [
                  Expanded(
                    child: TextField(
                      controller: _input,
                      decoration: const InputDecoration(
                        border: OutlineInputBorder(),
                        hintText: 'Command...',
                      ),
                      onSubmitted: (value) {
                        _send('$value\n');
                        _input.clear();
                      },
                    ),
                  ),
                  const SizedBox(width: 8),
                  FilledButton(
                    onPressed: () {
                      _send('${_input.text}\n');
                      _input.clear();
                    },
                    child: const Text('Send'),
                  ),
                ],
              ),
            ),
          ],
        ],
      ),
    );
  }
}
