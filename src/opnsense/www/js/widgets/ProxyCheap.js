import BaseTableWidget from './BaseTableWidget.js';

export default class ProxyCheap extends BaseTableWidget {
    constructor() {
        super();
    }

    getMarkup() {
        const $container = $('<div></div>');
        const $table = this.createTable('proxycheap-widget-table', {
            headerPosition: 'none'
        });
        $container.append($table);
        return $container;
    }

    async onWidgetTick() {
        const data = await this.ajaxCall('/api/proxycheap/service/stats');
        if (!data || !data.ok) {
            return;
        }
        const bal = data.account && data.account.balance != null
            ? `$${Number(data.account.balance).toFixed(2)}`
            : '-';
        const rows = [
            [this.translations.xray, data.xray_running ? this.translations.running : this.translations.stopped],
            [this.translations.balance, bal],
            [this.translations.proxies, `${data.proxy_healthy || 0} / ${data.proxy_total || 0}`],
        ];
        this.updateTable('proxycheap-widget-table', rows);
    }
}
