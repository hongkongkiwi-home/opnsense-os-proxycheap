/*
 * OPNsense Dashboard Widget for os-proxycheap Proxies
 */

const esc = (v) => $('<div>').text(v == null ? '' : String(v)).html();

const injectStyles = () => {
    if (document.getElementById('pc-px-styles')) return;
    const style = document.createElement('style');
    style.id = 'pc-px-styles';
    style.textContent = `
        .pc-px-root { container-type: inline-size; min-width: 0; overflow: hidden; padding: 10px 12px 12px; display: flex; flex-direction: column; gap: 8px; font-variant-numeric: tabular-nums; }
        .pc-px-summary { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; padding-bottom: 6px; border-bottom: 1px solid rgba(148, 163, 184, 0.18); font-size: 11.5px; }
        .pc-px-pill { display: inline-flex; align-items: center; gap: 5px; padding: 2px 8px; border-radius: 999px; font-size: 11px; font-weight: 600; line-height: 1.3; white-space: nowrap; }
        .pc-px-pill.ok { background: rgba(34, 197, 94, 0.16); color: #22c55e; border: 1px solid rgba(34, 197, 94, 0.38); }
        .pc-px-pill.warn { background: rgba(245, 158, 11, 0.16); color: #f59e0b; border: 1px solid rgba(245, 158, 11, 0.40); }
        .pc-px-pill.err { background: rgba(239, 68, 68, 0.16); color: #ef4444; border: 1px solid rgba(239, 68, 68, 0.40); }
        .pc-px-pill.muted { background: rgba(148, 163, 184, 0.12); color: #9ca3af; border: 1px solid rgba(148, 163, 184, 0.28); }
        .pc-px-dot { width: 6px; height: 6px; border-radius: 50%; background: currentColor; flex-shrink: 0; }
        .pc-px-list { display: flex; flex-direction: column; gap: 6px; }
        .pc-px-row { display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 8px; padding: 8px 10px; border-radius: 7px; background: rgba(148, 163, 184, 0.08); border: 1px solid rgba(148, 163, 184, 0.20); }
        .pc-px-main { display: flex; flex-direction: column; gap: 2px; min-width: 0; flex: 1 1 140px; }
        .pc-px-name { font-size: 12.5px; font-weight: 700; line-height: 1.25; overflow-wrap: break-word; }
        .pc-px-ip { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 11px; opacity: 0.72; overflow-wrap: anywhere; }
        .pc-px-meta { display: flex; align-items: center; flex-wrap: wrap; gap: 6px; }
        .pc-px-empty { text-align: center; padding: 18px 12px; border-radius: 8px; border: 1px dashed rgba(148, 163, 184, 0.30); background: rgba(148, 163, 184, 0.05); display: flex; flex-direction: column; align-items: center; gap: 8px; }
        .pc-px-empty-title { font-size: 12.5px; font-weight: 600; opacity: 0.9; }
        .pc-px-empty-sub { font-size: 11.5px; opacity: 0.68; }
        .pc-px-link { display: inline-flex; align-items: center; gap: 5px; font-size: 11.5px; font-weight: 600; color: #38bdf8; text-decoration: none; padding: 3px 10px; border-radius: 999px; border: 1px solid rgba(56, 189, 248, 0.38); background: rgba(56, 189, 248, 0.10); }
        .pc-px-link:hover { background: rgba(56, 189, 248, 0.20); color: #7dd3fc; text-decoration: none; }
    `;
    document.head.appendChild(style);
};

export default class ProxyCheapProxies extends BaseTableWidget {
    constructor() {
        super();
        this.tickTimeout = 30;
        this._lastData = null;
        this._retryCount = 0;
    }

    getGridOptions() {
        return {
            minW: 4,
            sizeToContent: 360
        };
    }

    getMarkup() {
        injectStyles();
        const $container = $('<div class="pc-px-root" id="proxycheap-proxies-widget-body"></div>');
        $container.html('<div class="pc-px-empty"><div class="pc-px-empty-sub">Loading...</div></div>');
        return $container;
    }

    async onWidgetTick() {
        const $root = $('#proxycheap-proxies-widget-body');
        let data = null;
        try {
            data = await this.ajaxCall('/api/proxycheap/proxy/search');
        } catch (_e) {
            data = null;
        }
        if (!data || !Array.isArray(data.rows)) {
            if (this._lastData) {
                return;
            }
            if (!this._retryCount) {
                this._retryCount = 1;
                setTimeout(() => { this.onWidgetTick(); }, 800);
                return;
            }
            if (this._retryCount === 1) {
                this._retryCount = 2;
                setTimeout(() => { this.onWidgetTick(); }, 2000);
                return;
            }
            $root.html(`<div class="pc-px-empty"><span class="pc-px-pill muted"><span class="pc-px-dot"></span>${esc(this.translations.unavailable || 'Unavailable')}</span></div>`);
            return;
        }
        this._retryCount = 0;
        this._lastData = data;

        const enabled = data.rows.filter((r) => String(r.enabled) === '1');
        if (enabled.length === 0) {
            $root.html(`
                <div class="pc-px-empty">
                    <div class="pc-px-empty-title">${esc(this.translations.no_proxies || 'No enabled proxies')}</div>
                    <a class="pc-px-link" href="/ui/proxycheap/index/proxies">Manage Proxies &rarr;</a>
                </div>
            `);
            return;
        }

        let healthyCount = 0;
        let congestedCount = 0;
        let downCount = 0;

        const itemsHtml = enabled.map((r) => {
            const name = `${r.flag ? r.flag + ' ' : ''}${r.name || r.tag || r.host || '-'}`;
            const star = String(r.is_default) === '1' ? ' <i class="fa fa-star text-warning"></i>' : '';
            const exitIp = r.exit_ip || r.public_ip || '-';
            let stCls = 'muted';
            let stText = this.translations.unknown || 'Unknown';
            if (r.healthy === '1' && r.congested === '1') {
                stCls = 'warn';
                stText = this.translations.congested || 'Congested';
                congestedCount++;
            } else if (r.healthy === '1') {
                stCls = 'ok';
                stText = this.translations.healthy || 'Healthy';
                healthyCount++;
            } else if (r.healthy === '0') {
                stCls = 'err';
                stText = this.translations.down || 'Down';
                downCount++;
            }

            let latHtml = '<span class="pc-px-pill muted">-</span>';
            if (r.latency_ms != null && r.latency_ms !== '') {
                const ms = Number(r.latency_ms);
                const latCls = ms < 80 ? 'ok' : (ms < 180 ? 'warn' : 'err');
                latHtml = `<span class="pc-px-pill ${latCls}">${esc(ms)} ms</span>`;
            }

            return `
                <div class="pc-px-row">
                    <div class="pc-px-main">
                        <div class="pc-px-name">${esc(name)}${star}</div>
                        <div class="pc-px-ip">${esc(exitIp)}</div>
                    </div>
                    <div class="pc-px-meta">
                        <span class="pc-px-pill ${stCls}"><span class="pc-px-dot"></span>${esc(stText)}</span>
                        ${latHtml}
                    </div>
                </div>
            `;
        }).join('');

        const summaryHtml = `
            <div class="pc-px-summary">
                <span class="pc-px-pill ok"><span class="pc-px-dot"></span>${healthyCount} ${esc(this.translations.healthy || 'Healthy')}</span>
                ${congestedCount > 0 ? `<span class="pc-px-pill warn"><span class="pc-px-dot"></span>${congestedCount} ${esc(this.translations.congested || 'Congested')}</span>` : ''}
                ${downCount > 0 ? `<span class="pc-px-pill err"><span class="pc-px-dot"></span>${downCount} ${esc(this.translations.down || 'Down')}</span>` : ''}
            </div>
        `;

        $root.html(`${summaryHtml}<div class="pc-px-list">${itemsHtml}</div>`);
    }
}
