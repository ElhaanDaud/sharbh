import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'ffi/bridge.dart';
import 'net/gateway.dart';
import 'net/models.dart';
import 'screens/approvals.dart';
import 'screens/board.dart';
import 'screens/diff.dart';
import 'screens/pair.dart';
import 'screens/roadmap.dart';
import 'screens/terminal.dart';
import 'theme/tokens.dart';

const String _defaultGatewayUrl = String.fromEnvironment(
  'SRX_GATEWAY_URL',
  defaultValue: 'http://127.0.0.1:7840',
);
const String _defaultToken = String.fromEnvironment('SRX_TOKEN', defaultValue: '');
const bool _defaultTvKiosk = bool.fromEnvironment('SRX_TV_KIOSK', defaultValue: false);

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  runApp(const SharbhApp());
}

/// Unified Sharbh adaptive client for iOS, iPadOS, Android, Tablet, Web, and TV kiosk.
class SharbhApp extends StatefulWidget {
  const SharbhApp({super.key});

  @override
  State<SharbhApp> createState() => _SharbhAppState();
}

class _SharbhAppState extends State<SharbhApp> with WidgetsBindingObserver {
  late final SrxMobileBridge _bridge;
  late final GatewayClient _client;
  StreamSubscription<GatewaySnapshot>? _sseSub;

  SrxThemeId _themeId = SrxThemeId.sharbhDark;
  bool _cvdSafe = false;
  int _selectedTab = 0;
  bool _daemonConnected = false;
  String? _diffWorktreeId;

  List<WorktreeRecord> _worktrees = const [];
  List<RunRecord> _runs = const [];
  List<LiveSessionInfo> _sessions = const [];
  List<PendingApprovalRecord> _approvals = const [];
  List<GateRecord> _gates = const [];
  List<PairedDeviceRecord> _pairs = const [];
  List<PlanListItem> _planItems = const [];
  String _planMermaid = '';
  List<SwarmPushEvent> _swarmEvents = const [];

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    _bridge = SrxMobileBridge.open();
    _client = GatewayClient(
      baseUrl: _defaultGatewayUrl,
      token: _defaultToken,
      tvKiosk: _defaultTvKiosk,
    );
    _refresh();
    _startSse();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    final phase = switch (state) {
      AppLifecycleState.resumed => LifecyclePhase.foreground,
      AppLifecycleState.inactive => LifecyclePhase.backgroundGrace,
      AppLifecycleState.paused || AppLifecycleState.hidden || AppLifecycleState.detached =>
        LifecyclePhase.suspendNow,
    };
    _bridge.setLifecycle(phase);
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    _sseSub?.cancel();
    _client.dispose();
    _bridge.dispose();
    super.dispose();
  }

  void _startSse() {
    _sseSub?.cancel();
    if (_client.token.isEmpty) return;
    _sseSub = _client.connectSse().listen(
      (snap) {
        if (!mounted) return;
        setState(() {
          _daemonConnected = true;
          _worktrees = snap.worktrees;
          _runs = snap.runs;
          _sessions = snap.sessions;
          _approvals = snap.approvals;
          _planItems = snap.planItems;
          _planMermaid = snap.planMermaid;
          _swarmEvents = snap.swarmEvents;
        });
      },
      onError: (_) {
        if (mounted) {
          setState(() => _daemonConnected = false);
        }
      },
    );
  }

  Future<void> _refresh() async {
    try {
      final h = await _client.health();
      final connected = h['daemon_connected'] == true;
      if (!mounted) return;
      setState(() => _daemonConnected = connected);
      if (!connected || _client.token.isEmpty) return;

      final worktrees = await _client.listWorktrees();
      final runs = await _client.listRuns();
      final sessions = await _client.listSessions();
      final approvals = await _client.listApprovals();
      final pairs = await _client.listPairs();
      final gates = runs.isNotEmpty ? await _client.listGates(runs.first.id) : <GateRecord>[];
      String planMermaid = _planMermaid;
      List<PlanListItem> planItems = _planItems;
      try {
        final graph = await _client.planGraph();
        planMermaid = graph.mermaid;
      } catch (_) {
        // Keep previous roadmap when older gateways lack /api/v1/plan/graph.
      }
      try {
        final listResp = await _client.listPlanItems();
        planItems = listResp.items;
      } catch (_) {
        // Keep previous plan items when older gateways lack /api/v1/plan/items.
      }
      if (!mounted) return;
      setState(() {
        _worktrees = worktrees;
        _runs = runs;
        _sessions = sessions;
        _approvals = approvals;
        _pairs = pairs;
        _gates = gates;
        _planMermaid = planMermaid;
        _planItems = planItems;
      });
    } catch (_) {
      if (mounted) {
        setState(() => _daemonConnected = false);
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final pages = [
      BoardScreen(
        client: _client,
        worktrees: _worktrees,
        runs: _runs,
        swarmEvents: _swarmEvents,
        onRefresh: _refresh,
        onInspectDiff: (id) {
          setState(() {
            _diffWorktreeId = id;
            _selectedTab = 2;
          });
        },
      ),
      TerminalScreen(
        client: _client,
        sessions: _sessions,
        onRefresh: _refresh,
      ),
      DiffScreen(
        client: _client,
        worktrees: _worktrees,
        initialWorktreeId: _diffWorktreeId,
      ),
      RoadmapScreen(
        client: _client,
        livePlanItems: _planItems,
        livePlanMermaid: _planMermaid,
        liveSwarmEvents: _swarmEvents,
      ),
      ApprovalsScreen(
        client: _client,
        approvals: _approvals,
        gates: _gates,
        onRefresh: _refresh,
      ),
      PairScreen(
        client: _client,
        pairs: _pairs,
        themeId: _themeId,
        cvdSafe: _cvdSafe,
        daemonConnected: _daemonConnected,
        onConfigChanged: (url, token) async {
          _client.baseUrl = url;
          _client.token = token;
          await _refresh();
          _startSse();
        },
        onThemeChanged: (themeId, cvdSafe) {
          setState(() {
            _themeId = themeId;
            _cvdSafe = cvdSafe;
          });
        },
        onRefresh: _refresh,
      ),
    ];

    return MaterialApp(
      title: 'Sharbh',
      theme: SrxPalette.buildTheme(_themeId, cvdSafe: _cvdSafe),
      home: _client.tvKiosk
          ? _TvWallboardShell(pages: pages)
          : LayoutBuilder(
              builder: (context, constraints) {
                final width = constraints.maxWidth;
                if (width >= 1200) {
                  // Wide Web / Desktop 3-pane cockpit.
                  return Row(
                    children: [
                      Expanded(flex: 3, child: pages[0]),
                      const VerticalDivider(width: 1),
                      Expanded(flex: 4, child: pages[1]),
                      const VerticalDivider(width: 1),
                      Expanded(flex: 3, child: pages[2]),
                    ],
                  );
                }
                if (width >= 600) {
                  // Tablet NavigationRail + active view.
                  return Scaffold(
                    body: Row(
                      children: [
                        NavigationRail(
                          selectedIndex: _selectedTab,
                          onDestinationSelected: (idx) =>
                              setState(() => _selectedTab = idx),
                          destinations: const [
                            NavigationRailDestination(
                              icon: Icon(Icons.view_kanban_outlined),
                              label: Text('Board'),
                            ),
                            NavigationRailDestination(
                              icon: Icon(Icons.terminal),
                              label: Text('Terminal'),
                            ),
                            NavigationRailDestination(
                              icon: Icon(Icons.difference),
                              label: Text('Diff'),
                            ),
                            NavigationRailDestination(
                              icon: Icon(Icons.account_tree_outlined),
                              label: Text('Roadmap'),
                            ),
                            NavigationRailDestination(
                              icon: Icon(Icons.verified_user_outlined),
                              label: Text('Approvals'),
                            ),
                            NavigationRailDestination(
                              icon: Icon(Icons.settings_outlined),
                              label: Text('Pair'),
                            ),
                          ],
                        ),
                        const VerticalDivider(width: 1),
                        Expanded(child: pages[_selectedTab]),
                      ],
                    ),
                  );
                }
                // Phone compact bottom-navigation shell.
                return Scaffold(
                  body: pages[_selectedTab],
                  bottomNavigationBar: NavigationBar(
                    selectedIndex: _selectedTab,
                    onDestinationSelected: (idx) =>
                        setState(() => _selectedTab = idx),
                    destinations: const [
                      NavigationDestination(
                        icon: Icon(Icons.view_kanban_outlined),
                        label: 'Board',
                      ),
                      NavigationDestination(
                        icon: Icon(Icons.terminal),
                        label: 'Terminal',
                      ),
                      NavigationDestination(
                        icon: Icon(Icons.difference),
                        label: 'Diff',
                      ),
                      NavigationDestination(
                        icon: Icon(Icons.account_tree_outlined),
                        label: 'Roadmap',
                      ),
                      NavigationDestination(
                        icon: Icon(Icons.verified_user_outlined),
                        label: 'Approvals',
                      ),
                      NavigationDestination(
                        icon: Icon(Icons.settings_outlined),
                        label: 'Pair',
                      ),
                    ],
                  ),
                );
              },
            ),
    );
  }
}

class _TvWallboardShell extends StatefulWidget {
  const _TvWallboardShell({required this.pages});

  final List<Widget> pages;

  @override
  State<_TvWallboardShell> createState() => _TvWallboardShellState();
}

class _TvWallboardShellState extends State<_TvWallboardShell> {
  int _focused = 0;

  void _move(int delta) {
    setState(() => _focused = (_focused + delta) % widget.pages.length);
  }

  @override
  Widget build(BuildContext context) {
    return Focus(
      autofocus: true,
      onKeyEvent: (_, event) {
        if (event is KeyDownEvent) {
          if (event.logicalKey == LogicalKeyboardKey.arrowRight) {
            _move(1);
            return KeyEventResult.handled;
          }
          if (event.logicalKey == LogicalKeyboardKey.arrowLeft) {
            _move(widget.pages.length - 1);
            return KeyEventResult.handled;
          }
          if (event.logicalKey == LogicalKeyboardKey.arrowDown) {
            _move(2);
            return KeyEventResult.handled;
          }
          if (event.logicalKey == LogicalKeyboardKey.arrowUp) {
            _move(widget.pages.length - 2);
            return KeyEventResult.handled;
          }
        }
        return KeyEventResult.ignored;
      },
      child: Scaffold(
        body: GridView.count(
          crossAxisCount: 2,
          children: List.generate(widget.pages.length, (i) {
            final focused = i == _focused;
            return DecoratedBox(
              decoration: BoxDecoration(
                border: Border.all(
                  color: focused
                      ? Theme.of(context).colorScheme.primary
                      : Colors.transparent,
                  width: 3,
                ),
              ),
              child: widget.pages[i],
            );
          }),
        ),
      ),
    );
  }
}
