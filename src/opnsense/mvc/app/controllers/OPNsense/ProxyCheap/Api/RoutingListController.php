<?php

namespace OPNsense\ProxyCheap\Api;

use OPNsense\Base\ApiMutableModelControllerBase;

class RoutingListController extends ApiMutableModelControllerBase
{
    protected static $internalModelName = 'routinglist';
    protected static $internalModelClass = 'OPNsense\ProxyCheap\RoutingList';

    public function searchAction()
    {
        return $this->searchBase('lists.list', [
            'enabled', 'name', 'tag', 'source_type', 'source_url',
            'format_parser', 'refresh_interval_hours', 'notes'
        ], 'name');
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
