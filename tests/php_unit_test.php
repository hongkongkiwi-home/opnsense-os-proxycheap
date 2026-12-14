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

// 8. Menu placement: VPN → Upstream Proxies (three levels, no deeper — see base_menu_system.volt)
$menuPath = __DIR__ . '/../src/opnsense/mvc/app/models/OPNsense/ProxyCheap/Menu/Menu.xml';
$menu = @simplexml_load_file($menuPath);
assertTrue($menu !== false, 'valid menu XML');
$menuRoots = array_values(array_map(static fn($n) => $n->getName(), iterator_to_array($menu->children())));
assertTrue($menuRoots === ['VPN'], 'menu root is VPN only, got: ' . implode(',', $menuRoots));
assertTrue(isset($menu->VPN->UpstreamProxies), 'VPN menu exposes an Upstream Proxies area');
assertTrue((string)$menu->VPN->UpstreamProxies['VisibleName'] === 'Upstream Proxies', 'container is labelled Upstream Proxies');
$expectedPages = ['ProxyCheapOverview', 'ProxyCheapUpstream', 'ProxyCheapRouting', 'ProxyCheapSettings', 'ProxyCheapDiagnostics'];
$menuLeaves = array_values(array_map(static fn($n) => $n->getName(), iterator_to_array($menu->VPN->UpstreamProxies->children())));
assertTrue($menuLeaves === $expectedPages, 'Upstream Proxies exposes 5 pages in order, got: ' . implode(',', $menuLeaves));
$menuLabels = array_values(array_map(static fn($n) => (string)$n['VisibleName'], iterator_to_array($menu->VPN->UpstreamProxies->children())));
assertTrue($menuLabels === ['Overview', 'Proxy List', 'Routing & Rules', 'Account & Settings', 'Diagnostics & Logs'], 'page labels stay unique, got: ' . implode(',', $menuLabels));
assertTrue(!in_array('Upstream Proxies', $menuLabels, true), 'page label does not repeat the container name');
foreach ($menu->VPN->UpstreamProxies->children() as $leaf) {
    assertTrue(str_starts_with((string)$leaf['url'], '/ui/proxycheap/'), "menu url under /ui/proxycheap/: {$leaf->getName()}");
    assertTrue($leaf->count() === 0, "no fourth menu level under VPN/Proxies: {$leaf->getName()}");
    assertTrue((string)$leaf['url'] !== '/ui/proxycheap/index' || (string)$leaf['VisibleName'] === 'Overview', 'Overview is the default landing page');
}
$acl = @simplexml_load_file(__DIR__ . '/../src/opnsense/mvc/app/models/OPNsense/ProxyCheap/ACL/ACL.xml');
assertTrue($acl !== false, 'valid ACL XML');
assertTrue((string)$acl->{'page-services-proxycheap'}->name === 'VPN: Upstream Proxies: Proxy-Cheap', 'ACL label matches VPN → Upstream Proxies placement');

// 9. Provider pluggability: config field, configd action, payload labelling
$general = @simplexml_load_file(__DIR__ . '/../src/opnsense/mvc/app/models/OPNsense/ProxyCheap/General.xml');
assertTrue($general !== false, 'valid General.xml');
$providerField = $general->items->provider ?? null;
assertTrue($providerField !== null, 'General.xml declares a provider field');
assertTrue((string)$providerField->Default === 'proxycheap', 'provider defaults to proxycheap');
$providerOptions = array_map('strval', array_keys(iterator_to_array($providerField->OptionValues->children())));
assertTrue(in_array('proxycheap', $providerOptions, true), 'provider options include proxycheap');

$actionsRaw = (string)file_get_contents(__DIR__ . '/../src/opnsense/service/conf/actions.d/actions_proxycheap.conf');
assertTrue(str_contains($actionsRaw, "[providers]"), 'configd exposes a providers action');
assertTrue(
    preg_match('/\[providers\]\s*\ncommand:.*proxycheap-daemon providers/s', $actionsRaw) === 1,
    'providers action runs the daemon registry command'
);

$mappedDefault = ProxyResolver::mapApiProxy(['id' => 'x1', 'connection' => ['connectIp' => '1.2.3.4', 'socks5Port' => 8002], 'proxyType' => 'SOCKS5']);
assertTrue($mappedDefault['source'] === 'proxycheap', 'mapApiProxy defaults source to proxycheap');
$mappedOtheProvider = ProxyResolver::mapApiProxy(['id' => 'x2', 'connection' => ['connectIp' => '1.2.3.5', 'httpPort' => 8000]], 'brightdata');
assertTrue($mappedOtheProvider['source'] === 'brightdata', 'mapApiProxy labels source from the provider id');

$syncScript = (string)file_get_contents(__DIR__ . '/../src/opnsense/scripts/OPNsense/ProxyCheap/sync_proxies.php');
assertTrue(str_contains($syncScript, "\$decoded['provider']"), 'sync_proxies.php reads the payload provider');
assertTrue(!str_contains($syncScript, "\$node->source = 'proxycheap';"), 'sync_proxies.php no longer hardcodes the provider label');

$volt = (string)file_get_contents(__DIR__ . '/../src/opnsense/mvc/app/views/OPNsense/ProxyCheap/index.volt');
assertTrue(str_contains($volt, '/api/proxycheap/general/providers'), 'UI loads the provider registry');
foreach (['whitelist_ip', 'rotate_ip', 'change_protocol'] as $cap) {
    assertTrue(str_contains($volt, "pcCap('{$cap}')"), "UI gates {$cap} on the provider capability");
}

echo "OK: all PHP unit tests and XML checks passed.\n";
