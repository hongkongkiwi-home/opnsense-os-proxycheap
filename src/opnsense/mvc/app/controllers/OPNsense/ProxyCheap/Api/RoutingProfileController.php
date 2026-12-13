<?php

namespace OPNsense\ProxyCheap\Api;

use OPNsense\Base\ApiMutableModelControllerBase;

class RoutingProfileController extends ApiMutableModelControllerBase
{
    protected static $internalModelName = 'routingprofile';
    protected static $internalModelClass = 'OPNsense\ProxyCheap\RoutingProfile';

    public function searchAction()
    {
        $res = $this->searchBase('profiles.profile', [
            'enabled', 'name', 'description', 'rules_json', 'default_action', 'default_proxy_uuid'
        ], 'name');
        if (isset($res['rows']) && is_array($res['rows'])) {
            foreach ($res['rows'] as &$row) {
                $rules = json_decode((string)($row['rules_json'] ?? '[]'), true);
                $row['rule_count'] = is_array($rules) ? count($rules) : 0;
            }
            unset($row);
        }
        return $res;
    }

    public function getAction($uuid = null)
    {
        $res = $this->getBase('routingprofile', 'profiles.profile', $uuid);
        if ($uuid === null && isset($res['routingprofile']) && is_array($res['routingprofile'])) {
            $res['routingprofile']['enabled'] = '1';
            $res['routingprofile']['rules_json'] = '[]';
        }
        return $res;
    }

    public function addAction()
    {
        return $this->addBase('routingprofile', 'profiles.profile');
    }

    public function setAction($uuid = null)
    {
        return $this->setBase('routingprofile', 'profiles.profile', $uuid);
    }

    public function delAction($uuid)
    {
        return $this->delBase('profiles.profile', $uuid);
    }

    public function toggleAction($uuid, $enabled = null)
    {
        return $this->toggleBase('profiles.profile', $uuid, $enabled);
    }
}
