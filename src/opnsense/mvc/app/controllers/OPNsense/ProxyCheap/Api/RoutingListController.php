<?php

namespace OPNsense\ProxyCheap\Api;

use OPNsense\Base\ApiMutableModelControllerBase;
use OPNsense\Core\Backend;

class RoutingListController extends ApiMutableModelControllerBase
{
    protected static $internalModelName = 'routinglist';
    protected static $internalModelClass = 'OPNsense\ProxyCheap\RoutingList';

    private function loadSyncMeta(): array
    {
        $path = '/var/db/proxycheap/lists_meta.json';
        if (!is_file($path)) {
            return [];
        }
        $data = json_decode((string)@file_get_contents($path), true);
        return is_array($data) ? $data : [];
    }

    public function searchAction()
    {
        $res = $this->searchBase('lists.list', [
            'enabled', 'name', 'tag', 'source_type', 'source_url',
            'format_parser', 'refresh_interval_hours', 'notes'
        ], 'name');
        $meta = $this->loadSyncMeta();
        if (isset($res['rows']) && is_array($res['rows'])) {
            foreach ($res['rows'] as &$row) {
                $key = 'custom/' . ($row['tag'] ?? '');
                $m = $meta[$key] ?? [];
                $row['entry_count'] = (int)($m['entry_count'] ?? 0);
                $row['last_sync_ts'] = (int)($m['last_sync_ts'] ?? 0);
                $row['last_error'] = (string)($m['last_error'] ?? '');
            }
            unset($row);
        }
        return $res;
    }

    public function syncAction($uuid = null)
    {
        if (!$this->request->isPost()) {
            return ['ok' => false, 'error' => 'POST required'];
        }
        $node = $this->getModel()->lists->list->$uuid ?? null;
        if ($node === null) {
            return ['ok' => false, 'error' => 'Routing list not found'];
        }
        $tag = trim((string)$node->tag);
        if (!preg_match('/^[a-z0-9][a-z0-9-]{0,47}$/', $tag)) {
            return ['ok' => false, 'error' => 'Invalid tag'];
        }
        $backend = new Backend();
        $raw = trim((string)$backend->configdpRun('proxycheap synclist', ['custom/' . $tag]));
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : ['ok' => false, 'raw' => $raw];
    }

    public function syncAllAction()
    {
        if (!$this->request->isPost()) {
            return ['ok' => false, 'error' => 'POST required'];
        }
        $backend = new Backend();
        $raw = trim((string)$backend->configdRun('proxycheap synclists'));
        $decoded = json_decode($raw, true);
        return is_array($decoded) ? $decoded : ['ok' => false, 'raw' => $raw];
    }

    public function getAction($uuid = null)
    {
        return $this->getBase('routinglist', 'lists.list', $uuid);
    }

    public function addAction()
    {
        return $this->addBase('routinglist', 'lists.list');
    }

    public function setAction($uuid = null)
    {
        return $this->setBase('routinglist', 'lists.list', $uuid);
    }

    public function delAction($uuid)
    {
        return $this->delBase('lists.list', $uuid);
    }

    public function toggleAction($uuid, $enabled = null)
    {
        return $this->toggleBase('lists.list', $uuid, $enabled);
    }
}
