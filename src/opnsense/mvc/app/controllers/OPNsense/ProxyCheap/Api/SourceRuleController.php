<?php

namespace OPNsense\ProxyCheap\Api;

use OPNsense\Base\ApiMutableModelControllerBase;
use OPNsense\ProxyCheap\RoutingProfile;
use OPNsense\ProxyCheap\UpstreamProxy;

class SourceRuleController extends ApiMutableModelControllerBase
{
    protected static $internalModelName = 'sourcerule';
    protected static $internalModelClass = 'OPNsense\ProxyCheap\SourceRule';

    public function searchAction()
    {
        return $this->searchBase('rules.rule', [
            'enabled', 'priority', 'name', 'match_type', 'source_value',
            'action', 'target_proxy_uuid', 'routing_profile_uuid'
        ], 'priority');
    }

    public function getAction($uuid = null)
    {
        $res = $this->getBase('sourcerule', 'rules.rule', $uuid);
        if (isset($res['sourcerule']) && is_array($res['sourcerule'])) {
            $selProxy = is_string($res['sourcerule']['target_proxy_uuid'] ?? '')
                ? trim($res['sourcerule']['target_proxy_uuid'])
                : '';
            $pOpts = ['' => ['value' => gettext('None'), 'selected' => $selProxy === '' ? 1 : 0]];
            $pm = new UpstreamProxy();
            foreach ($pm->proxies->proxy->iterateItems() as $pUuid => $p) {
                $pOpts[$pUuid] = ['value' => (string)$p->name, 'selected' => ($selProxy === $pUuid) ? 1 : 0];
            }
            $res['sourcerule']['target_proxy_uuid'] = $pOpts;

            $selProf = is_string($res['sourcerule']['routing_profile_uuid'] ?? '')
                ? trim($res['sourcerule']['routing_profile_uuid'])
                : '';
            $rOpts = ['' => ['value' => gettext('None'), 'selected' => $selProf === '' ? 1 : 0]];
            $rm = new RoutingProfile();
            foreach ($rm->profiles->profile->iterateItems() as $rUuid => $rp) {
                $rOpts[$rUuid] = ['value' => (string)$rp->name, 'selected' => ($selProf === $rUuid) ? 1 : 0];
            }
            $res['sourcerule']['routing_profile_uuid'] = $rOpts;
        }
        return $res;
    }

    public function addAction()
    {
        return $this->addBase('sourcerule', 'rules.rule');
    }

    public function setAction($uuid = null)
    {
        return $this->setBase('sourcerule', 'rules.rule', $uuid);
    }

    public function delAction($uuid)
    {
        return $this->delBase('rules.rule', $uuid);
    }

    public function toggleAction($uuid, $enabled = null)
    {
        return $this->toggleBase('rules.rule', $uuid, $enabled);
    }
}
