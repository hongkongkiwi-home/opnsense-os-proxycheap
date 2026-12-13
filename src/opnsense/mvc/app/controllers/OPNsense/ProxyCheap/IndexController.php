<?php

namespace OPNsense\ProxyCheap;

use OPNsense\Base\IndexController as BaseIndexController;

class IndexController extends BaseIndexController
{
    private function renderSection(string $section): void
    {
        $this->view->curSection = $section;
        $this->view->generalForm = $this->getForm('general');
        $this->view->dialogProxy = $this->getForm('dialogProxy');
        $this->view->dialogSourceRule = $this->getForm('dialogSourceRule');
        $this->view->dialogRoutingList = $this->getForm('dialogRoutingList');
        $this->view->dialogRoutingProfile = $this->getForm('dialogRoutingProfile');
        $this->view->stealthTunnelsInstalled = class_exists('\OPNsense\StealthTunnels\ExitNode');
        $this->view->pick('OPNsense/ProxyCheap/index');
    }

    public function indexAction()
    {
        $this->renderSection('overview');
    }

    public function proxiesAction()
    {
        $this->renderSection('proxies');
    }

    public function routingAction()
    {
        $this->renderSection('routing');
    }

    public function settingsAction()
    {
        $this->renderSection('settings');
    }

    public function diagnosticsAction()
    {
        $this->renderSection('diagnostics');
    }
}
