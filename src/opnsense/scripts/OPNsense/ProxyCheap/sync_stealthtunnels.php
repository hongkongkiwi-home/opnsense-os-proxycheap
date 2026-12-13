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

$pcModel = new UpstreamProxy();
$exitModel = new \OPNsense\StealthTunnels\ExitNode();

$existingByTag = [];
foreach ($exitModel->exitnodes->exitnode->iterateItems() as $uuid => $en) {
    $tag = trim((string)$en->tag);
    if (str_starts_with($tag, 'pc-')) {
        $existingByTag[$tag] = [$uuid, $en];
    }
}

$seenTags = [];
$added = 0;
$updated = 0;
$disabled = 0;

foreach ($pcModel->proxies->proxy->iterateItems() as $uuid => $p) {
    if ((string)$p->source !== 'proxycheap') {
        continue;
    }
    $tag = trim((string)$p->tag);
    if ($tag === '' || !str_starts_with($tag, 'pc-')) {
        continue;
    }
    $seenTags[$tag] = true;

    if (isset($existingByTag[$tag])) {
        [$_eu, $en] = $existingByTag[$tag];
        $updated++;
    } else {
        $en = $exitModel->exitnodes->exitnode->add();
        $en->tag = $tag;
        $en->allow_self_service = '1';
        $en->priority = (string)$p->priority;
        $added++;
    }

    $cc = strtoupper(trim((string)$p->country_code));
    if (strlen($cc) !== 2 || !ctype_alpha($cc)) {
        $cc = 'US';
    }
    $en->enabled = (string)$p->enabled;
    $en->name = (string)$p->name;
    $en->country_code = $cc;
    $en->country_name = $cc;
    $en->provider_type = ProxyResolver::mapStealthTunnelsProviderType((string)$p->network_type);
    $en->protocol = strtolower((string)$p->protocol) === 'http' ? 'http' : 'socks5';
    $en->host = (string)$p->host;
    $en->port = (string)$p->port;
    $en->username = (string)$p->username;
    $en->password = (string)$p->password;
    $en->udp_enabled = (string)$p->udp_enabled;
    $en->ip_family = (string)$p->ip_family;
    $en->max_connections = (string)$p->max_connections;
    $en->max_bandwidth_mbps = (string)$p->max_bandwidth_mbps;
    $en->health_check_url = (string)$p->health_check_url;
    $en->notes = 'Synced from os-proxycheap (ID: ' . (string)$p->proxycheap_id . ')';
}

foreach ($existingByTag as $tag => [$eu, $en]) {
    if (!isset($seenTags[$tag]) && (string)$en->enabled === '1') {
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
