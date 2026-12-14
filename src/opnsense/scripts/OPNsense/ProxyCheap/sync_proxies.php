#!/usr/local/bin/php
<?php

require_once('config.inc');
require_once('util.inc');
require_once('/usr/local/opnsense/mvc/app/library/OPNsense/ProxyCheap/ProxyResolver.php');

use OPNsense\Core\Config;
use OPNsense\ProxyCheap\ProxyResolver;
use OPNsense\ProxyCheap\UpstreamProxy;

$payloadPath = $argv[1] ?? '/var/db/proxycheap_sync_payload.json';
if (!is_file($payloadPath)) {
    echo json_encode(['ok' => false, 'error' => "Payload not found: {$payloadPath}"]) . "\n";
    exit(1);
}

$decoded = json_decode((string)file_get_contents($payloadPath), true);
if (!is_array($decoded) || !isset($decoded['proxies']) || !is_array($decoded['proxies'])) {
    echo json_encode(['ok' => false, 'error' => 'Invalid sync payload JSON']) . "\n";
    exit(1);
}

// Provider that produced this payload (see docs/PROVIDERS.md). Older payloads
// predate the field and can only have come from Proxy-Cheap.
$provider = trim((string)($decoded['provider'] ?? 'proxycheap'));
if ($provider === '') {
    $provider = 'proxycheap';
}

$model = new UpstreamProxy();
$existingByPcId = [];
foreach ($model->proxies->proxy->iterateItems() as $uuid => $node) {
    $pcId = trim((string)$node->proxycheap_id);
    if ($pcId !== '') {
        $existingByPcId[$pcId] = [$uuid, $node];
    }
}

$seenIds = [];
$skipped = [];
$added = 0;
$updated = 0;
$disabled = 0;

foreach ($decoded['proxies'] as $raw) {
    if (!is_array($raw)) {
        continue;
    }
    $mapped = ProxyResolver::mapApiProxy($raw, $provider);
    $pcId = $mapped['proxycheap_id'];
    if ($pcId === '') {
        continue;
    }
    if (trim((string)($mapped['host'] ?? '')) === '' || (int)($mapped['port'] ?? 0) <= 0) {
        $skipped[] = ['id' => $pcId, 'reason' => 'missing host or port'];
        continue;
    }
    $seenIds[$pcId] = true;

    if (isset($existingByPcId[$pcId])) {
        [$_uuid, $node] = $existingByPcId[$pcId];
        $updated++;
    } else {
        $node = $model->proxies->proxy->add();
        $node->proxycheap_id = $pcId;
        $node->source = $provider;
        $node->name = $mapped['name'];
        $node->tag = $mapped['tag'];
        $node->udp_enabled = '1';
        $node->priority = '100';
        $node->health_check_url = 'https://1.1.1.1/cdn-cgi/trace';
        $added++;
    }

    $node->network_type = $mapped['network_type'];
    $node->country_code = $mapped['country_code'];
    $node->isp_name = $mapped['isp_name'];
    $node->protocol = $mapped['protocol'];
    $node->host = $mapped['host'];
    $node->public_ip = $mapped['public_ip'];
    $node->port = (string)$mapped['port'];
    $node->http_port = (string)$mapped['http_port'];
    $node->socks5_port = (string)$mapped['socks5_port'];
    $node->auth_type = $mapped['auth_type'];
    $node->username = $mapped['username'];
    $node->password = $mapped['password'];
    $node->whitelisted_ips = $mapped['whitelisted_ips'];
    $node->ip_family = $mapped['ip_family'];
    $node->expires_at = $mapped['expires_at'];
    $node->bandwidth_total = $mapped['bandwidth_total'];
    $node->bandwidth_used = $mapped['bandwidth_used'];
    $node->status = $mapped['status'];
    $node->auto_extend_enabled = $mapped['auto_extend_enabled'];
    if ($mapped['status'] !== 'ACTIVE') {
        $node->enabled = '0';
    }
}

foreach ($existingByPcId as $pcId => [$uuid, $node]) {
    if (!isset($seenIds[$pcId]) && (string)$node->source === $provider && (string)$node->enabled === '1') {
        $node->enabled = '0';
        $node->status = 'MISSING';
        $disabled++;
    }
}

$model->serializeToConfig();
Config::getInstance()->save();

echo json_encode([
    'ok' => true,
    'added' => $added,
    'updated' => $updated,
    'disabled' => $disabled,
    'skipped' => count($skipped),
    'skipped_items' => $skipped,
    'total_seen' => count($seenIds),
]) . "\n";
