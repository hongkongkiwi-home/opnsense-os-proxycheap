import BaseTableWidget from './BaseTableWidget.js';

const esc = (v) => $('<div>').text(v == null ? '' : String(v)).html();
const label = (cls, text) => `<span class="label label-${cls}">${esc(text)}</span>`;

export default class ProxyCheapProxies extends BaseTableWidget {
    constructor() {
        super();
        this.tickTimeout = 30;
    }

    getGridOptions() {
        return {
            sizeToContent: 360
        };
    }

    getMarkup() {
        const $container = $('<div></div>');
        const $table = this.createTable('proxycheap-proxies-widget-table', {
            headerPosition: 'top',
            headers: [
                this.translations.proxy,
                this.translations.status,
                this.translations.latency,
                this.translations.exit_ip,
            ]
        });
        $container.append($table);
        return $container;
    }

    async onWidgetTick() {
        const data = await this.ajaxCall('/api/proxycheap/proxy/search');
        if (!data || !Array.isArray(data.rows)) {
            this.updateTable('proxycheap-proxies-widget-table', [
                [label('default', this.translations.unavailable), '', '', '']
            ]);
            return;
        }
        const enabled = data.rows.filter((r) => String(r.enabled) === '1');
        if (enabled.length === 0) {
            this.updateTable('proxycheap-proxies-widget-table', [
                [esc(this.translations.no_proxies), '', '', '']
            ]);
            return;
        }
        const rows = enabled.map((r) => {
            const name = `${r.flag ? r.flag + ' ' : ''}${r.name || r.tag || r.host || '-'}`;
            const star = String(r.is_default) === '1' ? ' <i class="fa fa-star text-warning"></i>' : '';
            let statusHtml = label('default', this.translations.unknown);
            if (r.healthy === '1' && r.congested === '1') {
                statusHtml = label('warning', this.translations.congested);
            } else if (r.healthy === '1') {
                statusHtml = label('success', this.translations.healthy);
            } else if (r.healthy === '0') {
                statusHtml = label('danger', this.translations.down);
            }
            const latency = r.latency_ms != null && r.latency_ms !== ''
                ? `${Number(r.latency_ms)} ms`
                : '-';
            const exitIp = r.exit_ip || r.public_ip || '-';
            return [esc(name) + star, statusHtml, esc(latency), esc(exitIp)];
        });
        this.updateTable('proxycheap-proxies-widget-table', rows);
    }
}
