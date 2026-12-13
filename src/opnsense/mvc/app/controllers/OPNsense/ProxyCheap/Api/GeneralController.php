<?php

namespace OPNsense\ProxyCheap\Api;

use OPNsense\Base\ApiMutableModelControllerBase;
use OPNsense\Core\Backend;
use OPNsense\Core\Config;
use OPNsense\ProxyCheap\ProxyResolver;

class GeneralController extends ApiMutableModelControllerBase
{
    protected static $internalModelName = 'general';
    protected static $internalModelClass = 'OPNsense\ProxyCheap\General';

    public function testAuthAction()
    {
        if (!$this->request->isPost()) {
            return ['ok' => false, 'error' => 'POST required'];
        }
        $backend = new Backend();
        $raw = trim((string)$backend->configdRun('proxycheap testauth'));
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : ['ok' => false, 'raw' => $raw];
    }

    public function syncAccountAction()
    {
        if (!$this->request->isPost()) {
            return ['ok' => false, 'error' => 'POST required'];
        }
        $backend = new Backend();
        $raw = trim((string)$backend->configdRun('proxycheap syncaccount'));
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : ['ok' => false, 'raw' => $raw];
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
        return is_array($decoded) ? $decoded : ['ok' => false, 'raw' => $raw];
    }

    public function syncSelfServiceVpnAction()
    {
        if (!$this->request->isPost()) {
            return ['ok' => false, 'error' => 'POST required'];
        }
        $backend = new Backend();
        $raw = trim((string)$backend->configdRun('proxycheap syncselfservicevpn'));
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : ['ok' => false, 'raw' => $raw];
    }

    public function accountStatusAction()
    {
        return [
            'ok' => true,
            'account' => ProxyResolver::loadAccountState(),
            'selfservicevpn_installed' => class_exists('\OPNsense\SelfServiceVPN\ExitNode'),
        ];
    }

    public function interfacesAction()
    {
        $cfg = Config::getInstance()->object();
        $out = [];
        if (isset($cfg->interfaces)) {
            foreach ($cfg->interfaces->children() as $key => $ifNode) {
                $dev = trim((string)$ifNode->if);
                if ($dev === '' || str_starts_with($dev, 'awg')) {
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
