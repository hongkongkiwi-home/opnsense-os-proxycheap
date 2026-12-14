<?php

namespace OPNsense\ProxyCheap\Api;

use OPNsense\Base\ApiMutableModelControllerBase;
use OPNsense\Core\Backend;
use OPNsense\Core\Config;
use OPNsense\ProxyCheap\ProxyResolver;
use OPNsense\ProxyCheap\RoutingProfile;
use OPNsense\ProxyCheap\UpstreamProxy;

class GeneralController extends ApiMutableModelControllerBase
{
    protected static $internalModelName = 'general';
    protected static $internalModelClass = 'OPNsense\ProxyCheap\General';

    private function buildProxyOptions(string $selected, string $noneLabel): array
    {
        $opts = [
            '' => ['value' => gettext($noneLabel), 'selected' => $selected === '' ? 1 : 0],
        ];
        $pm = new UpstreamProxy();
        foreach ($pm->proxies->proxy->iterateItems() as $uuid => $p) {
            $opts[$uuid] = [
                'value' => (string)$p->name,
                'selected' => ($selected === $uuid) ? 1 : 0,
            ];
        }
        return $opts;
    }

    private function buildProfileOptions(string $selected, string $noneLabel): array
    {
        $opts = [
            '' => ['value' => gettext($noneLabel), 'selected' => $selected === '' ? 1 : 0],
        ];
        $rm = new RoutingProfile();
        foreach ($rm->profiles->profile->iterateItems() as $uuid => $rp) {
            $opts[$uuid] = [
                'value' => (string)$rp->name,
                'selected' => ($selected === $uuid) ? 1 : 0,
            ];
        }
        return $opts;
    }

    public function getAction()
    {
        $res = parent::getAction();
        if (isset($res['general']) && is_array($res['general'])) {
            $g = &$res['general'];
            $dp = is_string($g['default_proxy_uuid'] ?? '') ? trim($g['default_proxy_uuid']) : '';
            $fb = is_string($g['default_fallback_proxy_uuid'] ?? '') ? trim($g['default_fallback_proxy_uuid']) : '';
            $rp = is_string($g['default_routing_profile_uuid'] ?? '') ? trim($g['default_routing_profile_uuid']) : '';
            $g['default_proxy_uuid'] = $this->buildProxyOptions($dp, 'Direct WAN (No Default Proxy)');
            $g['default_fallback_proxy_uuid'] = $this->buildProxyOptions($fb, 'None (Use Failover Policy)');
            $g['default_routing_profile_uuid'] = $this->buildProfileOptions($rp, 'None (Use Connection Default Only)');
            unset($g);
        }
        return $res;
    }

    /**
     * Registry view for the GUI: which providers exist, which one is active, and
     * what each supports. The daemon owns the registry so PHP never duplicates
     * provider knowledge.
     */
    public function providersAction()
    {
        $backend = new Backend();
        $raw = trim((string)$backend->configdRun('proxycheap providers'));
        $decoded = json_decode($raw, true);
        if (is_array($decoded)) {
            return $decoded;
        }
        $g = new \OPNsense\ProxyCheap\General();
        return [
            'ok' => false,
            'configured' => (string)$g->provider,
            'providers' => [],
            'error' => $raw !== '' ? $raw : 'No output from daemon (run reconfigure after installing or upgrading)',
        ];
    }

    public function testAuthAction()
    {
        if (!$this->request->isPost()) {
            return ['ok' => false, 'error' => 'POST required'];
        }
        $backend = new Backend();
        $raw = trim((string)$backend->configdRun('proxycheap testauth'));
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : ['ok' => false, 'error' => $raw !== '' ? $raw : 'No output from daemon (check Account & Settings)', 'raw' => $raw];
    }

    public function syncAccountAction()
    {
        if (!$this->request->isPost()) {
            return ['ok' => false, 'error' => 'POST required'];
        }
        $backend = new Backend();
        $raw = trim((string)$backend->configdRun('proxycheap syncaccount'));
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : ['ok' => false, 'error' => $raw !== '' ? $raw : 'No output from daemon (check Account & Settings)', 'raw' => $raw];
    }

    public function whitelistWanAction()
    {
        if (!$this->request->isPost()) {
            return ['ok' => false, 'error' => 'POST required'];
        }
        $uuid = trim((string)$this->request->getPost('uuid', 'string', 'all'));
        if ($uuid === '') {
            $uuid = 'all';
        }
        $backend = new Backend();
        $raw = trim((string)$backend->configdpRun('proxycheap whitelistwan', [$uuid]));
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : ['ok' => false, 'error' => $raw !== '' ? $raw : 'No output from daemon (check Account & Settings)', 'raw' => $raw];
    }

    public function syncStealthTunnelsAction()
    {
        if (!$this->request->isPost()) {
            return ['ok' => false, 'error' => 'POST required'];
        }
        $backend = new Backend();
        $raw = trim((string)$backend->configdRun('proxycheap syncstealthtunnels'));
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : ['ok' => false, 'error' => $raw !== '' ? $raw : 'No output from daemon (check Account & Settings)', 'raw' => $raw];
    }

    public function accountStatusAction()
    {
        $g = new \OPNsense\ProxyCheap\General();
        $sessionToken = (string)$g->session_token;
        return [
            'ok' => true,
            'account' => ProxyResolver::loadAccountState(),
            'stealthtunnels_installed' => class_exists('\OPNsense\StealthTunnels\ExitNode'),
            'provider' => (string)$g->provider,
            'auth_mode' => (string)$g->auth_mode,
            'has_api_key' => trim((string)$g->api_key) !== '' && trim((string)$g->api_secret) !== '',
            'has_session_token' => trim($sessionToken) !== '',
            'session_expires_at' => ProxyResolver::jwtExpiry($sessionToken),
        ];
    }

    public function interfacesAction()
    {
        $cfg = Config::getInstance()->object();
        $out = [];
        if (isset($cfg->interfaces)) {
            $excludedPrefixes = ['awg', 'tailscale', 'zt', 'wg', 'ovpn', 'tun', 'tap', 'gif', 'gre', 'enc', 'lo', 'pflog', 'pfsync', 'ipsec'];
            foreach ($cfg->interfaces->children() as $key => $ifNode) {
                $dev = trim((string)$ifNode->if);
                if ($dev === '') {
                    continue;
                }
                $skip = false;
                foreach ($excludedPrefixes as $pfx) {
                    if (str_starts_with($dev, $pfx)) {
                        $skip = true;
                        break;
                    }
                }
                if ($skip) {
                    continue;
                }
                $descr = trim((string)$ifNode->descr);
                $out[] = [
                    'key' => (string)$key,
                    'device' => $dev,
                    'label' => $descr !== '' ? "{$descr} ({$key} / {$dev})" : "{$key} ({$dev})",
                ];
            }
        }
        return ['interfaces' => $out];
    }

    public function aliasesAction()
    {
        $cfg = Config::getInstance()->object();
        $out = [];
        if (isset($cfg->OPNsense->Firewall->Alias->aliases->alias)) {
            foreach ($cfg->OPNsense->Firewall->Alias->aliases->alias as $alias) {
                $name = trim((string)$alias->name);
                if ($name !== '') {
                    $out[] = [
                        'name' => $name,
                        'type' => trim((string)$alias->type),
                    ];
                }
            }
        }
        return ['aliases' => $out];
    }
}
