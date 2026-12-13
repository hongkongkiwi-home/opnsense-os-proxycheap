<?php

namespace OPNsense\ProxyCheap\Api;

use OPNsense\Base\ApiMutableModelControllerBase;
use OPNsense\Core\Backend;
use OPNsense\Core\Config;
use OPNsense\ProxyCheap\General;
use OPNsense\ProxyCheap\ProxyResolver;

class ProxyController extends ApiMutableModelControllerBase
{
    protected static $internalModelName = 'proxy';
    protected static $internalModelClass = 'OPNsense\ProxyCheap\UpstreamProxy';

    public function searchAction()
    {
        $result = $this->searchBase('proxies.proxy', [
            'enabled', 'source', 'proxycheap_id', 'name', 'tag', 'network_type',
            'country_code', 'isp_name', 'protocol', 'host', 'public_ip', 'port',
            'auth_type', 'whitelisted_ips', 'ip_family', 'max_connections',
            'priority', 'expires_at', 'bandwidth_total', 'bandwidth_used',
            'status', 'local_dedicated_port'
        ], 'priority');

        if (empty($result['rows']) || !is_array($result['rows'])) {
            return $result;
        }
        $general = new General();
        $defaultUuid = trim((string)$general->default_proxy_uuid);
        $health = ProxyResolver::loadHealthState();
        foreach ($result['rows'] as &$row) {
            $uuid = $row['uuid'] ?? '';
            $h = $health[$uuid] ?? null;
            $row['flag'] = ProxyResolver::countryFlag((string)($row['country_code'] ?? ''));
            $row['is_default'] = ($defaultUuid !== '' && $uuid === $defaultUuid) ? '1' : '0';
            $row['healthy'] = $h === null ? 'unknown' : (!empty($h['healthy']) ? '1' : '0');
            $row['congested'] = !empty($h['congested']) ? '1' : '0';
            $row['latency_ms'] = $h['latency_ms'] ?? null;
            $row['exit_ip'] = $h['exit_ip'] ?? '';
            $row['last_error'] = $h['error'] ?? '';
            $row['checked_at'] = $h['checked_at'] ?? '';
        }
        unset($row);
        return $result;
    }

    public function getAction($uuid = null)
    {
        $res = $this->getBase('proxy', 'proxies.proxy', $uuid);
        if (isset($res['proxy']) && is_array($res['proxy'])) {
            $selected = is_string($res['proxy']['fallback_proxy_uuid'] ?? '')
                ? trim($res['proxy']['fallback_proxy_uuid'])
                : '';
            $opts = [
                '' => ['value' => gettext('None (Use Policy)'), 'selected' => $selected === '' ? 1 : 0],
            ];
            foreach ($this->getModel()->proxies->proxy->iterateItems() as $pUuid => $p) {
                if ($uuid !== null && $pUuid === $uuid) {
                    continue;
                }
                $opts[$pUuid] = [
                    'value' => (string)$p->name,
                    'selected' => ($selected === $pUuid) ? 1 : 0,
                ];
            }
            $res['proxy']['fallback_proxy_uuid'] = $opts;
        }
        return $res;
    }

    public function addAction()
    {
        return $this->addBase('proxy', 'proxies.proxy');
    }

    public function setAction($uuid = null)
    {
        return $this->setBase('proxy', 'proxies.proxy', $uuid);
    }

    public function delAction($uuid)
    {
        return $this->delBase('proxies.proxy', $uuid);
    }

    public function toggleAction($uuid, $enabled = null)
    {
        return $this->toggleBase('proxies.proxy', $uuid, $enabled);
    }

    public function setDefaultAction($uuid = null)
    {
        if (!$this->request->isPost()) {
            return ['ok' => false, 'error' => 'POST required'];
        }
        $general = new General();
        $general->default_proxy_uuid = $uuid !== null ? (string)$uuid : '';
        $general->serializeToConfig();
        Config::getInstance()->save();
        return ['ok' => true, 'default_proxy_uuid' => (string)$general->default_proxy_uuid];
    }

    public function testAction($uuid = null)
    {
        if (!$this->request->isPost() || $uuid === null) {
            return ['ok' => false, 'error' => 'POST with uuid required'];
        }
        $backend = new Backend();
        $raw = trim((string)$backend->configdpRun('proxycheap testproxy', [$uuid]));
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : ['ok' => false, 'raw' => $raw];
    }

    public function checkAllAction()
    {
        if (!$this->request->isPost()) {
            return ['ok' => false, 'error' => 'POST required'];
        }
        $backend = new Backend();
        $raw = trim((string)$backend->configdRun('proxycheap healthcheck'));
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : ['ok' => false, 'raw' => $raw];
    }

    public function changeProtocolAction($uuid = null)
    {
        if (!$this->request->isPost() || $uuid === null) {
            return ['ok' => false, 'error' => 'POST with uuid required'];
        }
        $protocol = strtoupper(trim((string)$this->request->getPost('protocol', 'string', '')));
        if (!in_array($protocol, ['HTTP', 'SOCKS5'], true)) {
            return ['ok' => false, 'error' => 'protocol must be HTTP or SOCKS5'];
        }
        $backend = new Backend();
        $raw = trim((string)$backend->configdpRun('proxycheap changeprotocol', [$uuid, $protocol]));
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : ['ok' => false, 'raw' => $raw];
    }

    public function rotateIpAction($uuid = null)
    {
        if (!$this->request->isPost() || $uuid === null) {
            return ['ok' => false, 'error' => 'POST with uuid required'];
        }
        $backend = new Backend();
        $raw = trim((string)$backend->configdpRun('proxycheap rotateip', [$uuid]));
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : ['ok' => false, 'raw' => $raw];
    }

    public function whitelistIpAction($uuid = null)
    {
        if (!$this->request->isPost() || $uuid === null) {
            return ['ok' => false, 'error' => 'POST with uuid required'];
        }
        $backend = new Backend();
        $raw = trim((string)$backend->configdpRun('proxycheap whitelistwan', [$uuid]));
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : ['ok' => false, 'raw' => $raw];
    }

    public function setAutoExtendAction($uuid = null)
    {
        if (!$this->request->isPost() || $uuid === null) {
            return ['ok' => false, 'error' => 'POST with uuid required'];
        }
        $enabled = $this->request->getPost('enabled', 'string', '0');
        $flag = in_array((string)$enabled, ['1', 'true', 'yes', 'on'], true) ? '1' : '0';
        $backend = new Backend();
        $raw = trim((string)$backend->configdpRun('proxycheap setautoextend', [$uuid, $flag]));
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : ['ok' => false, 'raw' => $raw];
    }
}
