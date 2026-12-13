import BaseTableWidget from './BaseTableWidget.js';

const esc = (v) => $('<div>').text(v == null ? '' : String(v)).html();
const label = (cls, text) => `<span class="label label-${cls}">${esc(text)}</span>`;

export default class ProxyCheap extends BaseTableWidget {
    constructor() {
        super();
        this.tickTimeout = 15;
    }

    getGridOptions() {
        return {
            sizeToContent: 260
        };
    }

    getMarkup() {
        const $container = $('<div></div>');
        const $table = this.createTable('proxycheap-widget-table', {
            headerPosition: 'left'
        });
        $container.append($table);
        return $container;
    }

    async onWidgetTick() {
        const data = await this.ajaxCall('/api/proxycheap/service/stats');
        if (!data || !data.ok) {
            this.updateTable('proxycheap-widget-table', [
                [[this.translations.status], label('default', this.translations.unavailable)]
            ]);
            return;
        }
        const total = Number(data.proxy_total || 0);
        const healthy = Number(data.proxy_healthy || 0);
        let proxyCls = 'default';
        if (total > 0) {
            if (healthy === total) {
                proxyCls = 'success';
            } else if (healthy > 0) {
                proxyCls = 'warning';
            } else {
                proxyCls = 'danger';
            }
        }
        const bal = data.account && data.account.balance != null
            ? `$${Number(data.account.balance).toFixed(2)}`
            : '-';
        const rows = [
            [[this.translations.xray], data.xray_running ? label('success', this.translations.running) : label('danger', this.translations.stopped)],
            [[this.translations.balance], esc(bal)],
            [[this.translations.proxies], label(proxyCls, `${healthy} / ${total}`)],
            [[this.translations.transparent], data.transparent_enabled ? label('info', this.translations.enabled) : label('default', this.translations.disabled)],
            [[this.translations.local_proxy], data.local_proxy_enabled ? label('info', this.translations.enabled) : label('default', this.translations.disabled)],
        ];
        this.updateTable('proxycheap-widget-table', rows);
    }
}
