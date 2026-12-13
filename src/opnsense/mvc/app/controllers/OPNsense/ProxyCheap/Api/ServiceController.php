<?php

namespace OPNsense\ProxyCheap\Api;

use OPNsense\Base\ApiControllerBase;
use OPNsense\Core\Backend;

class ServiceController extends ApiControllerBase
{
    public function reconfigureAction()
    {
        if (!$this->request->isPost()) {
            return ['ok' => false, 'error' => 'POST required'];
        }
        $backend = new Backend();
        $backend->configdRun('template reload OPNsense/ProxyCheap');
        $raw = trim((string)$backend->configdRun('proxycheap reconfigure'));
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : ['ok' => false, 'raw' => $raw];
    }

    public function startAction()
    {
        if (!$this->request->isPost()) {
            return ['ok' => false, 'error' => 'POST required'];
        }
        $backend = new Backend();
        return ['ok' => true, 'output' => trim((string)$backend->configdRun('proxycheap start'))];
    }

    public function stopAction()
    {
        if (!$this->request->isPost()) {
            return ['ok' => false, 'error' => 'POST required'];
        }
        $backend = new Backend();
        return ['ok' => true, 'output' => trim((string)$backend->configdRun('proxycheap stop'))];
    }

    public function restartAction()
    {
        if (!$this->request->isPost()) {
            return ['ok' => false, 'error' => 'POST required'];
        }
        $backend = new Backend();
        return ['ok' => true, 'output' => trim((string)$backend->configdRun('proxycheap restart'))];
    }

    public function statusAction()
    {
        $backend = new Backend();
        $raw = trim((string)$backend->configdRun('proxycheap status'));
        return ['ok' => true, 'status' => str_contains($raw, 'is running') ? 'running' : 'stopped', 'raw' => $raw];
    }

    public function statsAction()
    {
        $backend = new Backend();
        $raw = trim((string)$backend->configdRun('proxycheap stats'));
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : ['ok' => false, 'raw' => $raw];
    }

    public function listPresetsAction()
    {
        $backend = new Backend();
        $raw = trim((string)$backend->configdRun('proxycheap listpresets'));
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : ['lists' => []];
    }

    public function logsAction()
    {
        $target = trim((string)$this->request->get('target', 'string', 'xray'));
        $lines = (string)(int)$this->request->get('lines', 'int', 120);
        if (!in_array($target, ['xray', 'daemon'], true)) {
            $target = 'xray';
        }
        $backend = new Backend();
        return ['ok' => true, 'target' => $target, 'logs' => (string)$backend->configdpRun('proxycheap logs', [$target, $lines])];
    }

    public function pfRulesAction()
    {
        $backend = new Backend();
        return ['ok' => true, 'rules' => (string)$backend->configdRun('proxycheap pfrules')];
    }

    public function bootstrapAction()
    {
        if (!$this->request->isPost()) {
            return ['ok' => false, 'error' => 'POST required'];
        }
        $backend = new Backend();
        $raw = trim((string)$backend->configdRun('proxycheap bootstrap'));
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : ['ok' => false, 'raw' => $raw];
    }
}
