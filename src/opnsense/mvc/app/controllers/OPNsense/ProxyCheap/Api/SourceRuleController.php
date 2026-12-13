<?php

namespace OPNsense\ProxyCheap\Api;

use OPNsense\Base\ApiMutableModelControllerBase;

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
        return $this->getBase('sourcerule', 'rules.rule', $uuid);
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
