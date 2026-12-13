<?php
declare(strict_types=1);

require_once __DIR__ . '/../src/opnsense/mvc/app/library/OPNsense/ProxyCheap/ProxyResolver.php';

use OPNsense\ProxyCheap\ProxyResolver;

function assertTrue(bool $cond, string $msg): void
{
    if (!$cond) {
        fwrite(STDERR, "FAIL: {$msg}\n");
        exit(1);
    }
}

// 1. Failover chain with cycle protection & kill-switch policies
$proxies = [
    'p1' => ['enabled' => '1', 'tag' => 'pc-1', 'fallback_proxy_uuid' => 'p2', 'overload_action' => 'failover_next'],
    'p2' => ['enabled' => '1', 'tag' => 'pc-2', 'fallback_proxy_uuid' => 'p1', 'overload_action' => 'failover_next'],
];
$health = [
    'p1' => ['healthy' => true],
    'p2' => ['healthy' => true],
];
$r1 = ProxyResolver::resolveTarget('p1', '', 'fallback_then_block', $proxies, $health);
assertTrue($r1['outbound_tag'] === 'proxy-pc-1' && $r1['failed_over'] === false, 'primary healthy');

$health['p1']['healthy'] = false;
$r2 = ProxyResolver::resolveTarget('p1', '', 'fallback_then_block', $proxies, $health);
assertTrue($r2['outbound_tag'] === 'proxy-pc-2' && $r2['failed_over'] === true, 'failover to backup');

$health['p2']['healthy'] = false;
$r3 = ProxyResolver::resolveTarget('p1', '', 'fallback_then_block', $proxies, $health);
assertTrue($r3['mode'] === 'block' && $r3['outbound_tag'] === 'block', 'kill-switch block');

$r4 = ProxyResolver::resolveTarget('p1', '', 'fallback_then_direct', $proxies, $health);
assertTrue($r4['mode'] === 'direct' && $r4['outbound_tag'] === 'direct', 'fallback to direct');

// 2. Congestion spillover
$health['p1'] = ['healthy' => true, 'congested' => true];
$health['p2'] = ['healthy' => true, 'congested' => false];
$r5 = ProxyResolver::resolveTarget('p1', '', 'fallback_then_direct', $proxies, $health);
assertTrue($r5['outbound_tag'] === 'proxy-pc-2' && $r5['failed_over'] === true, 'congestion spillover');

// 3. Proxy-Cheap API object mapping
$mapped = ProxyResolver::mapApiProxy([
    'id' => 1410379,
    'status' => 'ACTIVE',
    'networkType' => 'RESIDENTIAL_STATIC',
    'countryCode' => 'US',
    'proxyType' => 'SOCKS5',
    'connection' => [
        'connectIp' => '45.10.20.30',
        'publicIp' => '45.10.20.31',
        'httpPort' => 8000,
        'socks5Port' => 8002,
        'ipVersion' => 'IPv4',
    ],
    'authentication' => [
        'username' => 'user1',
        'password' => 'pass1',
        'whitelistedIps' => ['203.0.113.5'],
    ],
    'metadata' => ['ispName' => 'Comcast'],
    'bandwidth' => ['total' => 10, 'used' => 2.5],
    'autoExtendEnabled' => true,
]);
assertTrue($mapped['proxycheap_id'] === '1410379', 'mapped id');
assertTrue($mapped['tag'] === 'pc-1410379', 'mapped deterministic tag');
assertTrue($mapped['protocol'] === 'socks5' && $mapped['port'] === 8002, 'mapped socks5 port');
assertTrue($mapped['auth_type'] === 'USERNAME_PASSWORD', 'mapped auth type');
assertTrue($mapped['host'] === '45.10.20.30' && $mapped['public_ip'] === '45.10.20.31', 'mapped connect/public ip');
assertTrue($mapped['auto_extend_enabled'] === '1', 'mapped auto_extend');

// 4. os-stealth-tunnels provider_type mapping
assertTrue(ProxyResolver::mapStealthTunnelsProviderType('MOBILE_STATIC') === 'mobile', 'mobile type');
assertTrue(ProxyResolver::mapStealthTunnelsProviderType('DATACENTER_STATIC') === 'datacenter', 'datacenter type');
assertTrue(ProxyResolver::mapStealthTunnelsProviderType('RESIDENTIAL_STATIC') === 'residential', 'residential type');

// 5. XML model sanity check
$xmlFiles = glob(__DIR__ . '/../src/opnsense/mvc/app/models/OPNsense/ProxyCheap/*.xml');
$xmlFiles = array_merge($xmlFiles ?: [], glob(__DIR__ . '/../src/opnsense/mvc/app/controllers/OPNsense/ProxyCheap/forms/*.xml') ?: []);
assertTrue(count($xmlFiles) >= 10, 'expected >= 10 model/form XML files');
foreach ($xmlFiles as $xf) {
    $doc = @simplexml_load_file($xf);
    assertTrue($doc !== false, "valid XML: {$xf}");
}

// 6. Dashboard widget metadata & file sanity check
$widgetMetaPath = __DIR__ . '/../src/opnsense/www/js/widgets/Metadata/ProxyCheap.xml';
$widgetMetaRaw = (string)file_get_contents($widgetMetaPath);
$widgetMeta = @simplexml_load_string($widgetMetaRaw);
assertTrue($widgetMeta !== false, 'valid widget metadata XML');
assertTrue(preg_match('/<translations>.*?<!--.*?<\/translations>/s', $widgetMetaRaw) === 0, 'no XML comments inside <translations>');
foreach ($widgetMeta->children() as $wid => $entry) {
    $jsFile = __DIR__ . '/../src/opnsense/www/js/widgets/' . (string)$entry->filename;
    assertTrue(is_file($jsFile), "widget JS exists: {$wid}");
    assertTrue(str_starts_with((string)$entry->link, '/ui/'), "widget link starts with /ui/: {$wid}");
    assertTrue(count($entry->endpoints->endpoint) > 0, "widget declares endpoints: {$wid}");
    foreach ($entry->endpoints->endpoint as $ep) {
        assertTrue(str_starts_with((string)$ep, '/api/'), "widget endpoint starts with /api/: {$ep}");
    }
}

// 7. Session JWT extraction & expiry decoding
$samplePayload = rtrim(strtr(base64_encode('{"exp":1893456000,"sub":"u1"}'), '+/', '-_'), '=');
$sampleJwt = "eyJhbGciOiJIUzI1NiJ9.{$samplePayload}.sig_123-abc";
assertTrue(ProxyResolver::extractSessionJwt($sampleJwt) === $sampleJwt, 'raw jwt');
assertTrue(ProxyResolver::extractSessionJwt("Bearer {$sampleJwt}") === $sampleJwt, 'bearer jwt');
assertTrue(ProxyResolver::extractSessionJwt("Authorization: Bearer {$sampleJwt}") === $sampleJwt, 'auth header jwt');
assertTrue(ProxyResolver::extractSessionJwt("Cookie: a=1; JWTproduction={$sampleJwt}; b=2") === $sampleJwt, 'cookie header jwt');
assertTrue(ProxyResolver::jwtExpiry("JWTproduction={$sampleJwt}") === 1893456000, 'jwt exp decoded');
assertTrue(ProxyResolver::jwtExpiry('not-a-jwt') === null, 'invalid jwt exp null');

echo "OK: all PHP unit tests and XML checks passed.\n";
