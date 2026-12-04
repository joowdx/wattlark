<?php

declare(strict_types=1);

// T038: port of crates/wattlark-server/tests/netdiag.rs (T044): the OS diagnoser with a fake
// command runner (research.md R6, R13).

use App\Recorder\NetDiag\CmdOutput;
use App\Recorder\NetDiag\Diagnosis;
use App\Recorder\NetDiag\Os;
use App\Recorder\NetDiag\OsNetDiag;
use App\Recorder\NetDiag\Runner;

const ROUTE_MACOS = <<<'TXT'
       route to: default
    destination: default
           mask: default
        gateway: 192.168.1.1
      interface: en0
          flags: <UP,GATEWAY,DONE,STATIC,PRCLONING,GLOBAL>
     recvpipe  sendpipe  ssthresh  rtt,msec    rttvar  hopcount      mtu     expire
           0         0         0         0         0         0      1500         0

    TXT;

const ROUTE_MACOS_NONE = "route: writing to routing socket: not in table\n";

const PROC_NET_ROUTE = "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT\n"
    ."wlan0\t0001A8C0\t00000000\t0001\t0\t0\t600\t00FFFFFF\t0\t0\t0\n"
    ."wlan0\t00000000\t0101A8C0\t0003\t0\t0\t600\t00000000\t0\t0\t0\n";

const PROC_NET_ROUTE_NO_DEFAULT = "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT\n"
    ."wlan0\t0001A8C0\t00000000\t0001\t0\t0\t600\t00FFFFFF\t0\t0\t0\n";

const PING_MACOS_OK = <<<'TXT'
    PING 192.168.1.1 (192.168.1.1): 56 data bytes
    64 bytes from 192.168.1.1: icmp_seq=0 ttl=64 time=3.021 ms

    --- 192.168.1.1 ping statistics ---
    1 packets transmitted, 1 packets received, 0.0% packet loss
    round-trip min/avg/max/stddev = 3.021/3.021/3.021/0.000 ms

    TXT;

const PING_MACOS_LOST = <<<'TXT'
    PING 192.168.1.50 (192.168.1.50): 56 data bytes

    --- 192.168.1.50 ping statistics ---
    1 packets transmitted, 0 packets received, 100.0% packet loss

    TXT;

const PING_LINUX_OK = <<<'TXT'
    PING 192.168.1.1 (192.168.1.1) 56(84) bytes of data.
    64 bytes from 192.168.1.1: icmp_seq=1 ttl=64 time=1.84 ms

    --- 192.168.1.1 ping statistics ---
    1 packets transmitted, 1 received, 0% packet loss, time 0ms
    rtt min/avg/max/mdev = 1.842/1.842/1.842/0.000 ms

    TXT;

const PING_LINUX_LOST = <<<'TXT'
    PING 192.168.1.50 (192.168.1.50) 56(84) bytes of data.

    --- 192.168.1.50 ping statistics ---
    1 packets transmitted, 0 received, 100% packet loss, time 0ms

    TXT;

const NETDIAG_PLUG = '192.168.1.50';
const NETDIAG_GW = '192.168.1.1';

function ndOut(bool $success, string $stdout): CmdOutput
{
    return new CmdOutput($success, $stdout);
}

/** Scripted runner: answers by command line; records what was asked. */
final class NetdiagFakeRunner implements Runner
{
    /** @var array<string, CmdOutput> */
    private array $cmds = [];

    /** @var array<string, string> */
    private array $files = [];

    /** @var list<string> */
    private array $tcpOpen = [];

    private ?string $localIp = null;

    /** @var list<string> */
    private array $asked = [];

    public function cmd(string $line, CmdOutput $o): self
    {
        $this->cmds[$line] = $o;

        return $this;
    }

    public function file(string $path, string $text): self
    {
        $this->files[$path] = $text;

        return $this;
    }

    public function tcp(string $ip): self
    {
        $this->tcpOpen[] = $ip;

        return $this;
    }

    public function local(?string $ip): self
    {
        $this->localIp = $ip;

        return $this;
    }

    /** @return list<string> */
    public function asked(): array
    {
        return $this->asked;
    }

    public function run(string $program, array $args): ?CmdOutput
    {
        $line = implode(' ', [$program, ...$args]);
        $this->asked[] = $line;

        return $this->cmds[$line] ?? null;
    }

    public function readFile(string $path): ?string
    {
        $this->asked[] = "read {$path}";

        return $this->files[$path] ?? null;
    }

    public function tcpProbe(string $ip, int $port): bool
    {
        $this->asked[] = "tcp {$ip}:{$port}";

        return in_array($ip, $this->tcpOpen, true);
    }

    public function localIpFor(string $ip): ?string
    {
        return $this->localIp;
    }
}

function ndMacPing(string $ip): string
{
    return "ping -c 1 -t 2 {$ip}";
}

function ndLinuxPing(string $ip): string
{
    return "ping -c 1 -W 2 {$ip}";
}

function ndMacos(): NetdiagFakeRunner
{
    return (new NetdiagFakeRunner)
        ->local('192.168.1.20')
        ->cmd('route -n get default', ndOut(true, ROUTE_MACOS));
}

function ndCause(Diagnosis $d): string
{
    return $d->cause()->value;
}

test('default_gateway_from_route_output', function () {
    expect(OsNetDiag::parseMacosGateway(ROUTE_MACOS))->toBe('192.168.1.1')
        ->and(OsNetDiag::parseMacosGateway(ROUTE_MACOS_NONE))->toBeNull()
        ->and(OsNetDiag::parseLinuxGateway(PROC_NET_ROUTE))->toBe('192.168.1.1')
        ->and(OsNetDiag::parseLinuxGateway(PROC_NET_ROUTE_NO_DEFAULT))->toBeNull()
        ->and(OsNetDiag::parseLinuxGateway(''))->toBeNull();
});

test('ping_success_and_failure', function () {
    expect(OsNetDiag::pingOk(ndOut(true, PING_MACOS_OK)))->toBeTrue()
        ->and(OsNetDiag::pingOk(ndOut(true, PING_LINUX_OK)))->toBeTrue()
        ->and(OsNetDiag::pingOk(ndOut(false, PING_MACOS_LOST)))->toBeFalse()
        ->and(OsNetDiag::pingOk(ndOut(false, PING_LINUX_LOST)))->toBeFalse()
        // A zero exit with nothing received is still a failure.
        ->and(OsNetDiag::pingOk(ndOut(true, PING_LINUX_LOST)))->toBeFalse()
        ->and(OsNetDiag::pingOk(ndOut(false, '')))->toBeFalse();
});

test('no_route_to_the_plug_is_server_offline_and_nothing_is_pinged', function () {
    $r = ndMacos()->local(null);
    $d = (new OsNetDiag($r, Os::MacOs))->diagnose(NETDIAG_PLUG);
    expect(ndCause($d))->toBe('server_offline')
        ->and($r->asked())->toBe([]);
});

test('no_default_gateway_is_server_offline', function () {
    $r = (new NetdiagFakeRunner)
        ->local('192.168.1.20')
        ->cmd('route -n get default', ndOut(false, ROUTE_MACOS_NONE));
    $d = (new OsNetDiag($r, Os::MacOs))->diagnose(NETDIAG_PLUG);
    expect(ndCause($d))->toBe('server_offline');
});

test('silent_router_is_router_unreachable_and_the_plug_is_not_tried', function () {
    $r = ndMacos()->cmd(ndMacPing(NETDIAG_GW), ndOut(false, PING_MACOS_LOST));
    $d = (new OsNetDiag($r, Os::MacOs))->diagnose(NETDIAG_PLUG);
    expect(ndCause($d))->toBe('router_unreachable')
        ->and($d->detail())->toContain(NETDIAG_GW);
    foreach ($r->asked() as $a) {
        expect($a)->not->toContain(NETDIAG_PLUG);
    }
});

test('silent_plug_behind_a_live_router_is_plug_unreachable', function () {
    $r = ndMacos()
        ->cmd(ndMacPing(NETDIAG_GW), ndOut(true, PING_MACOS_OK))
        ->cmd(ndMacPing(NETDIAG_PLUG), ndOut(false, PING_MACOS_LOST));
    $d = (new OsNetDiag($r, Os::MacOs))->diagnose(NETDIAG_PLUG);
    expect(ndCause($d))->toBe('plug_unreachable')
        ->and($r->asked())->toContain('tcp '.NETDIAG_PLUG.':80');
});

test('plug_answering_ping_or_tcp_is_plug_error', function () {
    $r = ndMacos()
        ->cmd(ndMacPing(NETDIAG_GW), ndOut(true, PING_MACOS_OK))
        ->cmd(ndMacPing(NETDIAG_PLUG), ndOut(true, PING_MACOS_OK));
    $d = (new OsNetDiag($r, Os::MacOs))->diagnose(NETDIAG_PLUG);
    expect(ndCause($d))->toBe('plug_error');

    // ICMP filtered, but the plug's web port answers.
    $r = ndMacos()
        ->cmd(ndMacPing(NETDIAG_GW), ndOut(true, PING_MACOS_OK))
        ->cmd(ndMacPing(NETDIAG_PLUG), ndOut(false, PING_MACOS_LOST))
        ->tcp(NETDIAG_PLUG);
    $d = (new OsNetDiag($r, Os::MacOs))->diagnose(NETDIAG_PLUG);
    expect(ndCause($d))->toBe('plug_error');
});

test('unknown_plug_address_stops_at_the_router', function () {
    $r = ndMacos()->cmd(ndMacPing(NETDIAG_GW), ndOut(true, PING_MACOS_OK));
    $d = (new OsNetDiag($r, Os::MacOs))->diagnose(null);
    expect(ndCause($d))->toBe('plug_unreachable');
});

test('linux_reads_proc_net_route_and_uses_linux_ping_flags', function () {
    $r = (new NetdiagFakeRunner)
        ->local('192.168.1.20')
        ->file('/proc/net/route', PROC_NET_ROUTE)
        ->cmd(ndLinuxPing(NETDIAG_GW), ndOut(true, PING_LINUX_OK))
        ->cmd(ndLinuxPing(NETDIAG_PLUG), ndOut(false, PING_LINUX_LOST));
    $d = (new OsNetDiag($r, Os::Linux))->diagnose(NETDIAG_PLUG);
    expect(ndCause($d))->toBe('plug_unreachable')
        ->and($r->asked())->toContain('read /proc/net/route');

    $r = (new NetdiagFakeRunner)
        ->local('192.168.1.20')
        ->file('/proc/net/route', PROC_NET_ROUTE_NO_DEFAULT);
    $d = (new OsNetDiag($r, Os::Linux))->diagnose(NETDIAG_PLUG);
    expect(ndCause($d))->toBe('server_offline');
});
