<?php

namespace OPNsense\ProxyCheap;

class ProxyResolver
{
    public const HEALTH_FILE = '/var/db/proxycheap_health.json';
    public const ACCOUNT_FILE = '/var/db/proxycheap_account.json';

    public static function loadHealthState(string $path = self::HEALTH_FILE): array
    {
        if (!is_file($path)) {
            return [];
        }
        $data = json_decode((string)@file_get_contents($path), true);
        return is_array($data) ? $data : [];
    }

    public static function loadAccountState(string $path = self::ACCOUNT_FILE): array
    {
        if (!is_file($path)) {
            return [];
        }
        $data = json_decode((string)@file_get_contents($path), true);
        return is_array($data) ? $data : [];
    }

    public static function countryFlag(string $code): string
    {
        $cc = strtoupper(trim($code));
        if (strlen($cc) !== 2 || !ctype_alpha($cc)) {
            return '';
        }
        $first = mb_chr(0x1F1E6 + (ord($cc[0]) - ord('A')), 'UTF-8');
        $second = mb_chr(0x1F1E6 + (ord($cc[1]) - ord('A')), 'UTF-8');
        return $first . $second;
    }

    public static function buildChain(string $primaryUuid, string $fallbackUuid, array $proxies): array
    {
        $chain = [];
        $visited = [];
        foreach ([$primaryUuid, $fallbackUuid] as $start) {
            if ($start !== '' && isset($proxies[$start]) && !isset($visited[$start])) {
                $visited[$start] = true;
                $chain[] = $start;
            }
        }
        foreach ([$primaryUuid, $fallbackUuid] as $start) {
            if ($start === '' || !isset($proxies[$start])) {
                continue;
            }
            $cursor = $start;
            $cvis = [$cursor => true];
            for ($i = 0; $i < 8; $i++) {
                $next = trim((string)($proxies[$cursor]['fallback_proxy_uuid'] ?? ''));
                if ($next === '' || !isset($proxies[$next]) || isset($cvis[$next])) {
                    break;
                }
                $cvis[$next] = true;
                if (!isset($visited[$next])) {
                    $visited[$next] = true;
                    $chain[] = $next;
                }
                $cursor = $next;
            }
        }
        return $chain;
    }

    public static function resolveTarget(
        string $primaryUuid,
        string $fallbackUuid,
        string $policy,
        array $proxies,
        array $health
    ): array {
        $eff = $policy !== '' ? $policy : 'fallback_then_direct';
        if ($primaryUuid === '' || $eff === 'direct_only') {
            return [
                'mode' => 'direct',
                'outbound_tag' => 'direct',
                'active_proxy_uuid' => null,
                'failed_over' => false,
                'policy' => $eff,
            ];
        }
        $chain = self::buildChain($primaryUuid, $fallbackUuid, $proxies);
        foreach ($chain as $idx => $uuid) {
            $node = $proxies[$uuid];
            if ((string)($node['enabled'] ?? '0') !== '1') {
                continue;
            }
            $h = $health[$uuid] ?? null;
            $healthy = $h === null ? true : !empty($h['healthy']);
            $congested = !empty($h['congested']) && (($node['overload_action'] ?? 'failover_next') === 'failover_next');
            if ($healthy && !$congested) {
                $tag = strtolower(trim((string)preg_replace('/[^a-zA-Z0-9_\-]/', '-', (string)($node['tag'] ?? $uuid)), '-'));
                return [
                    'mode' => 'proxy',
                    'outbound_tag' => $tag === '' ? 'direct' : 'proxy-' . $tag,
                    'active_proxy_uuid' => $uuid,
                    'failed_over' => $idx > 0,
                    'policy' => $eff,
                ];
            }
        }
        if ($eff === 'fallback_then_block') {
            return [
                'mode' => 'block',
                'outbound_tag' => 'block',
                'active_proxy_uuid' => null,
                'failed_over' => true,
                'policy' => $eff,
            ];
        }
        return [
            'mode' => 'direct',
            'outbound_tag' => 'direct',
            'active_proxy_uuid' => null,
            'failed_over' => true,
            'policy' => $eff,
        ];
    }

    /**
     * Normalize a raw Proxy-Cheap API proxy JSON object into UpstreamProxy fields.
     */
    /**
     * Map one provider-neutral proxy object (the shape the daemon writes to the
     * sync payload) onto UpstreamProxy fields. `$provider` labels the row so a
     * later provider switch cannot silently adopt another provider's proxies.
     */
    public static function mapApiProxy(array $p, string $provider = 'proxycheap'): array
    {
        $provider = trim($provider) !== '' ? trim($provider) : 'proxycheap';
        $id = (string)($p['id'] ?? '');
        $conn = is_array($p['connection'] ?? null) ? $p['connection'] : [];
        $auth = is_array($p['authentication'] ?? null) ? $p['authentication'] : [];
        $meta = is_array($p['metadata'] ?? null) ? $p['metadata'] : [];
        $bw = is_array($p['bandwidth'] ?? null) ? $p['bandwidth'] : [];

        $host = trim((string)($conn['connectIp'] ?? $conn['publicIp'] ?? ''));
        $publicIp = trim((string)($conn['publicIp'] ?? $host));
        $httpPort = (int)($conn['httpPort'] ?? $conn['httpsPort'] ?? 0);
        $socks5Port = (int)($conn['socks5Port'] ?? 0);

        $ptype = strtoupper(trim((string)($p['proxyType'] ?? '')));
        if ($ptype === 'SOCKS5' || ($socks5Port > 0 && $ptype === '')) {
            $protocol = 'socks5';
            $port = $socks5Port > 0 ? $socks5Port : $httpPort;
        } else {
            $protocol = 'http';
            $port = $httpPort > 0 ? $httpPort : $socks5Port;
        }

        $username = trim((string)($auth['username'] ?? ''));
        $password = (string)($auth['password'] ?? '');
        $wlIps = is_array($auth['whitelistedIps'] ?? null) ? array_values(array_filter(array_map('strval', $auth['whitelistedIps']))) : [];
        $authType = ($username === '' && count($wlIps) > 0) ? 'IP_WHITELIST' : 'USERNAME_PASSWORD';

        $cc = strtoupper(trim((string)($p['countryCode'] ?? 'US')));
        if (strlen($cc) !== 2 || !ctype_alpha($cc)) {
            $cc = 'US';
        }
        $isp = trim((string)($meta['ispName'] ?? ''));
        $netType = trim((string)($p['networkType'] ?? 'RESIDENTIAL_STATIC'));
        $shortType = strtolower(str_replace('_', ' ', $netType));
        $name = sprintf('%s %s #%s%s', $cc, ucwords($shortType), $id, $isp !== '' ? ' (' . $isp . ')' : '');
        $slugId = preg_replace('/[^a-z0-9\-]/', '-', strtolower($id));
        $tag = substr('pc-' . trim((string)$slugId, '-'), 0, 32);
        if (strlen($tag) < 2) {
            $tag = 'pc-node';
        }

        $ipVer = strtoupper(trim((string)($conn['ipVersion'] ?? '')));
        $ipFamily = ($ipVer === 'IPV6') ? 'ipv6_only' : 'ipv4_only';

        $status = strtoupper(trim((string)($p['status'] ?? 'ACTIVE')));

        return [
            'proxycheap_id' => $id,
            'source' => $provider,
            'name' => $name,
            'tag' => $tag,
            'network_type' => $netType,
            'country_code' => $cc,
            'isp_name' => $isp,
            'protocol' => $protocol,
            'host' => $host,
            'public_ip' => $publicIp,
            'port' => $port > 0 ? $port : 1080,
            'http_port' => $httpPort,
            'socks5_port' => $socks5Port,
            'auth_type' => $authType,
            'username' => $username,
            'password' => $password,
            'whitelisted_ips' => implode(',', $wlIps),
            'ip_family' => $ipFamily,
            'expires_at' => trim((string)($p['expiresAt'] ?? '')),
            'bandwidth_total' => isset($bw['total']) ? (string)$bw['total'] : '',
            'bandwidth_used' => isset($bw['used']) ? (string)$bw['used'] : '',
            'status' => $status,
            'auto_extend_enabled' => !empty($p['autoExtendEnabled']) ? '1' : '0',
            'enabled' => ($status === 'ACTIVE' && $host !== '' && $port > 0) ? '1' : '0',
        ];
    }

    public static function extractSessionJwt(string $raw): string
    {
        $trimmed = trim(trim($raw), "\"'");
        if ($trimmed === '') {
            return '';
        }
        $jwtPattern = '[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+';
        if (preg_match('/(?:JWTproduction|JWTstaging|JWTlocal)=(' . $jwtPattern . ')/i', $trimmed, $m)) {
            return $m[1];
        }
        if (preg_match('/^(?:Authorization:\s*)?Bearer\s+["\']?(' . $jwtPattern . ')["\']?$/i', $trimmed, $m)) {
            return $m[1];
        }
        if (preg_match('/^' . $jwtPattern . '$/', $trimmed)) {
            return $trimmed;
        }
        return $trimmed;
    }

    public static function jwtExpiry(string $token): ?int
    {
        $jwt = self::extractSessionJwt($token);
        $parts = explode('.', $jwt);
        if (count($parts) !== 3) {
            return null;
        }
        $payloadB64 = strtr($parts[1], '-_', '+/');
        $pad = strlen($payloadB64) % 4;
        if ($pad > 0) {
            $payloadB64 .= str_repeat('=', 4 - $pad);
        }
        $raw = base64_decode($payloadB64, true);
        if ($raw === false) {
            return null;
        }
        $data = json_decode($raw, true);
        if (!is_array($data) || !isset($data['exp']) || !is_numeric($data['exp'])) {
            return null;
        }
        return (int)$data['exp'];
    }

    public static function mapStealthTunnelsProviderType(string $networkType): string
    {
        $nt = strtoupper($networkType);
        if (str_contains($nt, 'MOBILE')) {
            return 'mobile';
        }
        if (str_contains($nt, 'DATACENTER')) {
            return 'datacenter';
        }
        if (str_contains($nt, 'ISP')) {
            return 'isp';
        }
        return 'residential';
    }
}
