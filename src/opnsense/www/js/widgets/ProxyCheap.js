/*
 * OPNsense Dashboard Widget for os-proxycheap
 */

const esc = (v) => $('<div>').text(v == null ? '' : String(v)).html();

const injectStyles = () => {
    if (document.getElementById('pc-widget-styles')) return;
    const style = document.createElement('style');
    style.id = 'pc-widget-styles';
    style.textContent = `
        .pc-w-root { container-type: inline-size; min-width: 0; overflow: hidden; padding: 10px 12px 12px; display: flex; flex-direction: column; gap: 10px; font-variant-numeric: tabular-nums; }
        .pc-w-top { display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 8px; }
        .pc-w-bal { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 13px; font-weight: 700; padding: 3px 9px; border-radius: 999px; background: rgba(148, 163, 184, 0.12); border: 1px solid rgba(148, 163, 184, 0.28); }
        .pc-w-pill { display: inline-flex; align-items: center; gap: 5px; padding: 3px 9px; border-radius: 999px; font-size: 11.5px; font-weight: 600; line-height: 1.3; white-space: nowrap; }
        .pc-w-pill.ok { background: rgba(34, 197, 94, 0.16); color: #22c55e; border: 1px solid rgba(34, 197, 94, 0.38); }
        .pc-w-pill.warn { background: rgba(245, 158, 11, 0.16); color: #f59e0b; border: 1px solid rgba(245, 158, 11, 0.40); }
        .pc-w-pill.err { background: rgba(239, 68, 68, 0.16); color: #ef4444; border: 1px solid rgba(239, 68, 68, 0.40); }
        .pc-w-pill.info { background: rgba(56, 189, 248, 0.16); color: #38bdf8; border: 1px solid rgba(56, 189, 248, 0.38); }
        .pc-w-pill.muted { background: rgba(148, 163, 184, 0.12); color: #9ca3af; border: 1px solid rgba(148, 163, 184, 0.28); }
        .pc-w-dot { width: 7px; height: 7px; border-radius: 50%; flex-shrink: 0; background: currentColor; }
        .pc-w-dot.glow { box-shadow: 0 0 0 3px rgba(34, 197, 94, 0.22); }
        .pc-w-dot.err.glow { box-shadow: 0 0 0 3px rgba(239, 68, 68, 0.24); }
        .pc-w-kpis { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; padding-top: 8px; border-top: 1px solid rgba(148, 163, 184, 0.18); }
        @container (max-width: 340px) { .pc-w-kpis { grid-template-columns: repeat(2, minmax(0, 1fr)); } }
        @container (max-width: 220px) { .pc-w-kpis { grid-template-columns: 1fr; } }
        .pc-w-kpi { display: flex; flex-direction: column; gap: 4px; min-width: 0; }
        .pc-w-kpi-label { font-size: 10.5px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; opacity: 0.65; }
        .pc-w-empty { text-align: center; padding: 14px 10px; opacity: 0.75; font-size: 12.5px; }
    `;
    document.head.appendChild(style);
};

export default class ProxyCheap extends BaseTableWidget {
    constructor() {
        super();
        this.tickTimeout = 15;
        this._lastData = null;
        this._retryCount = 0;
    }

    getGridOptions() {
        return {
            minW: 4,
            sizeToContent: 280
        };
    }

    getMarkup() {
        injectStyles();
        const $container = $('<div class="pc-w-root" id="proxycheap-widget-body"></div>');
        $container.html('<div class="pc-w-empty">Loading...</div>');
        return $container;
    }

    async onWidgetTick() {
        const $root = $('#proxycheap-widget-body');
        let data = null;
        try {
            data = await this.ajaxCall('/api/proxycheap/service/stats');
        } catch (_e) {
            data = null;
        }
        if (!data || !data.ok) {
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
            $root.html(`<div class="pc-w-empty"><span class="pc-w-pill muted"><span class="pc-w-dot"></span>${esc(this.translations.unavailable || 'Unavailable')}</span></div>`);
            return;
        }
        this._retryCount = 0;
        this._lastData = data;

        const total = Number(data.proxy_total || 0);
        const healthy = Number(data.proxy_healthy || 0);
        let proxyCls = 'muted';
        if (total > 0) {
            if (healthy === total) {
                proxyCls = 'ok';
            } else if (healthy > 0) {
                proxyCls = 'warn';
            } else {
                proxyCls = 'err';
            }
        }
        const bal = data.account && data.account.balance != null
            ? `$${Number(data.account.balance).toFixed(2)}`
            : '-';
        const xrayPill = data.xray_running
            ? `<span class="pc-w-pill ok"><span class="pc-w-dot glow"></span>${esc(this.translations.xray || 'Xray')}: ${esc(this.translations.running || 'Running')}</span>`
            : `<span class="pc-w-pill err"><span class="pc-w-dot err glow"></span>${esc(this.translations.xray || 'Xray')}: ${esc(this.translations.stopped || 'Stopped')}</span>`;
        const modePill = (on) => on
            ? `<span class="pc-w-pill info">${esc(this.translations.enabled || 'Enabled')}</span>`
            : `<span class="pc-w-pill muted">${esc(this.translations.disabled || 'Disabled')}</span>`;

        $root.html(`
            <div class="pc-w-top">
                ${xrayPill}
                <span class="pc-w-bal" title="${esc(this.translations.balance || 'Balance')}">${esc(bal)}</span>
            </div>
            <div class="pc-w-kpis">
                <div class="pc-w-kpi">
                    <span class="pc-w-kpi-label">${esc(this.translations.proxies || 'Proxies')}</span>
                    <span class="pc-w-pill ${proxyCls}">${healthy} / ${total}</span>
                </div>
                <div class="pc-w-kpi">
                    <span class="pc-w-kpi-label">${esc(this.translations.transparent || 'Transparent Proxy')}</span>
                    ${modePill(data.transparent_enabled)}
                </div>
                <div class="pc-w-kpi">
                    <span class="pc-w-kpi-label">${esc(this.translations.local_proxy || 'Local Proxy')}</span>
                    ${modePill(data.local_proxy_enabled)}
                </div>
            </div>
        `);
    }
}
