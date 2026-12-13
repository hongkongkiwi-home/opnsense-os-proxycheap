<?php

function proxycheap_enabled()
{
    $model = new \OPNsense\ProxyCheap\General();
    return (string)$model->enabled === '1';
}

function proxycheap_firewall($fw)
{
    if (proxycheap_enabled()) {
        $fw->registerAnchor('proxycheap', 'nat');
        $fw->registerAnchor('proxycheap', 'rdr');
        $fw->registerAnchor('proxycheap', 'fw');
    }
}

function proxycheap_syslog()
{
    return [
        'proxycheap' => [
            'facility' => ['proxycheap', 'proxycheap-daemon'],
        ],
    ];
}

function proxycheap_services()
{
    $services = [];
    if (proxycheap_enabled()) {
        $services[] = [
            'description' => gettext('Proxy-Cheap Daemon (Rust)'),
            'configd' => [
                'restart' => ['proxycheap restart'],
                'start' => ['proxycheap start'],
                'stop' => ['proxycheap stop'],
            ],
            'name' => 'proxycheap',
            'pidfile' => '/var/run/proxycheap-daemon.pid',
        ];
    }
    return $services;
}
