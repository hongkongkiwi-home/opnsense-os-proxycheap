#!/usr/local/bin/php
<?php

require_once('config.inc');
require_once('util.inc');
require_once('/usr/local/opnsense/mvc/app/library/OPNsense/ProxyCheap/ProxyResolver.php');

use OPNsense\Core\Backend;
use OPNsense\Core\Config;
use OPNsense\ProxyCheap\ProxyResolver;
use OPNsense\ProxyCheap\UpstreamProxy;

if (!class_exists('\OPNsense\StealthTunnels\ExitNode')) {
    echo json_encode([
        'ok' => false,
        'installed' => false,
        'message' => 'os-stealth-tunnels is not installed on this OPNsense router.',
    ]) . "\n";
    exit(0);
}

if (class_exists('\OPNsense\StealthTunnels\ProxyCheapSync')) {
    $res = \OPNsense\StealthTunnels\ProxyCheapSync::reconcile(true, true);
    $reconf = '';
    if (!empty($res['changed'])) {
        $backend = new Backend();
        $reconf = trim((string)$backend->configdRun('stealthtunnels reconfigure'));
    }
    $res['stealthtunnels_reconfigure'] = $reconf;
    echo json_encode($res) . "\n";
    exit(0);
}

$pcModel = new UpstreamProxy();
$exitModel = new \OPNsense\StealthTunnels\ExitNode();

$existingByRef = [];
$existingByTag = [];
foreach ($exitModel->exitnodes->exitnode->iterateItems() as $uuid => $en) {
    $extRef = trim((string)$en->external_ref);
    if ((string)$en->external_source === 'proxycheap' && $extRef !== '') {
        $existingByRef[$extRef] = [$uuid, $en];
    }
    $tag = trim((string)$en->tag);
    if (str_starts_with($tag, 'pc-')) {
        $existingByTag[$tag] = [$uuid, $en];
    }
}

$seenUuids = [];
$added = 0;
$updated = 0;
$disabled = 0;

foreach ($pcModel->proxies->proxy->iterateItems() as $uuid => $p) {
    $host = trim((string)$p->host);
    if ($host === '') {
        continue;
    }
    $tag = strtolower(trim((string)$p->tag));
    if ($tag === '' || !str_starts_with($tag, 'pc-')) {
        $tag = 'pc-' . substr(preg_replace('/[^a-z0-9]/', '', strtolower($uuid)), 0, 8);
    }
    $tag = substr($tag, 0, 32);

    if (isset($existingByRef[$uuid])) {
        [$eu, $en] = $existingByRef[$uuid];
        $updated++;
    } elseif (isset($existingByTag[$tag])) {
        [$eu, $en] = $existingByTag[$tag];
        $updated++;
    } else {
        $en = $exitModel->exitnodes->exitnode->add();
        $eu = (string)$en->getAttributes()['uuid'];
        $en->tag = $tag;
        $en->allow_self_service = '1';
        $en->priority = (string)$p->priority;
        $en->enabled = (string)$p->enabled;
        $added++;
    }
    $seenUuids[$eu] = true;

    $cc = strtoupper(trim((string)$p->country_code));
    if (strlen($cc) !== 2 || !ctype_alpha($cc)) {
        $cc = 'US';
    }
    if ((string)$p->enabled !== '1') {
        $en->enabled = '0';
    }
    $en->name = (string)$p->name;
    $en->country_code = $cc;
    $en->country_name = $cc;
    $en->provider_type = ProxyResolver::mapStealthTunnelsProviderType((string)$p->network_type);
    $proto = strtolower((string)$p->protocol);
    $en->protocol = in_array($proto, ['socks5', 'socks5_tls', 'http', 'https'], true) ? $proto : 'socks5';
    $en->host = $host;
    $en->port = (string)$p->port;
    $en->username = (string)$p->username;
    $en->password = (string)$p->password;
    $en->udp_enabled = (string)$p->udp_enabled;
    $en->ip_family = (string)$p->ip_family;
    $en->max_connections = (string)$p->max_connections;
    $en->max_bandwidth_mbps = (string)$p->max_bandwidth_mbps;
    $en->health_check_url = (string)$p->health_check_url;
    $en->external_source = 'proxycheap';
    $en->external_ref = (string)$uuid;
    $en->notes = (string)$p->proxycheap_id !== ''
        ? 'Linked from os-proxycheap (ID: ' . (string)$p->proxycheap_id . ')'
        : 'Linked from os-proxycheap (' . (string)$p->source . ')';
}

foreach ($exitModel->exitnodes->exitnode->iterateItems() as $eu => $en) {
    $isLinked = ((string)$en->external_source === 'proxycheap') || ((string)$en->external_source === '' && str_starts_with((string)$en->tag, 'pc-'));
    if ($isLinked && !isset($seenUuids[$eu]) && (string)$en->enabled === '1') {
        $en->enabled = '0';
        $disabled++;
    }
}

$exitModel->serializeToConfig();
Config::getInstance()->save();

$backend = new Backend();
$reconf = trim((string)$backend->configdRun('stealthtunnels reconfigure'));

echo json_encode([
    'ok' => true,
    'installed' => true,
    'added' => $added,
    'updated' => $updated,
    'disabled' => $disabled,
    'stealthtunnels_reconfigure' => $reconf,
]) . "\n";
