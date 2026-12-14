{# OPNsense Proxy-Cheap Admin View #}
<style>
.pc-cards { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px; margin-bottom: 16px; }
@media (max-width: 1180px) { .pc-cards { grid-template-columns: repeat(2, minmax(0, 1fr)); } }
@media (max-width: 560px) { .pc-cards { grid-template-columns: 1fr; } }
.pc-card { border: 1px solid rgba(148, 163, 184, 0.24); border-radius: 8px; padding: 14px 16px; background: rgba(148, 163, 184, 0.06); min-width: 0; color: inherit; }
.pc-card-label { font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; opacity: 0.72; margin-bottom: 6px; }
.pc-card-value { font-size: 20px; font-weight: 700; line-height: 1.3; font-variant-numeric: tabular-nums; }
.pc-badge { display: inline-flex; align-items: center; gap: 5px; padding: 3px 9px; border-radius: 999px; font-size: 11.5px; font-weight: 600; line-height: 1.3; white-space: nowrap; }
.pc-badge-ok { background: rgba(34, 197, 94, 0.16); color: #22c55e; border: 1px solid rgba(34, 197, 94, 0.38); }
.pc-badge-warn { background: rgba(245, 158, 11, 0.16); color: #f59e0b; border: 1px solid rgba(245, 158, 11, 0.40); }
.pc-badge-err { background: rgba(239, 68, 68, 0.16); color: #ef4444; border: 1px solid rgba(239, 68, 68, 0.40); }
.pc-badge-info { background: rgba(56, 189, 248, 0.16); color: #38bdf8; border: 1px solid rgba(56, 189, 248, 0.38); }
.pc-log { background: rgba(15, 23, 42, 0.72); color: #e2e8f0; border: 1px solid rgba(148, 163, 184, 0.24); padding: 12px; border-radius: 6px; max-height: 360px; overflow: auto; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 12px; white-space: pre-wrap; word-break: break-word; }
.pc-toolbar { display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 14px; align-items: center; }
.pc-chips { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 6px; }
.pc-chip { cursor: pointer; display: inline-block; padding: 3px 9px; border-radius: 999px; font-size: 11.5px; font-weight: 600; background: rgba(56, 189, 248, 0.12); color: #38bdf8; border: 1px solid rgba(56, 189, 248, 0.38); }
.pc-chip:hover { background: rgba(56, 189, 248, 0.22); }
.pc-table-wrap { width: 100%; max-width: 100%; overflow-x: auto; -webkit-overflow-scrolling: touch; }
.pc-table-wrap .bootgrid-table { width: 100%; min-width: 720px; }
.pc-table-wrap .bootgrid-table th { white-space: nowrap; }
.pc-table-wrap .tabulator .tabulator-tableholder { min-height: 76px !important; }
.pc-table-wrap .tabulator .tabulator-placeholder { padding: 14px 12px 24px !important; }
.pc-rule-row { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 6px; align-items: center; }
.pc-rule-row input, .pc-rule-row select { font-size: 12px; flex: 1 1 140px; min-width: 0; }
#frm_general .tokenfield .token { background: rgba(56, 189, 248, 0.14); border-color: rgba(56, 189, 248, 0.40); color: inherit; }
#frm_general .tokenfield .token .close { color: inherit; opacity: 0.75; }
.pc-connect-card { border: 1px solid rgba(56, 189, 248, 0.34); border-radius: 10px; background: rgba(56, 189, 248, 0.05); padding: 14px 16px; margin-bottom: 16px; }
.pc-connect-hdr { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px; }
.pc-connect-title { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; font-size: 14px; font-weight: 700; margin: 0; }
.pc-connect-title i { color: #38bdf8; }
.pc-connect-body { margin-top: 12px; padding-top: 12px; border-top: 1px solid rgba(148, 163, 184, 0.20); }
.pc-connect-tabs { display: inline-flex; flex-wrap: wrap; gap: 6px; margin-bottom: 12px; }
.pc-connect-tab { cursor: pointer; border-radius: 999px; font-size: 12px; font-weight: 600; padding: 5px 12px; border: 1px solid rgba(148, 163, 184, 0.30); background: rgba(148, 163, 184, 0.08); color: inherit; }
.pc-connect-tab:hover { border-color: rgba(56, 189, 248, 0.50); }
.pc-connect-tab.active { background: rgba(56, 189, 248, 0.18); border-color: rgba(56, 189, 248, 0.55); color: #38bdf8; }
.pc-connect-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 10px; margin: 10px 0; }
.pc-connect-field label { display: block; font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.04em; opacity: 0.78; margin-bottom: 4px; }
.pc-connect-hint { font-size: 12px; opacity: 0.80; margin: 6px 0 8px; }
.pc-connect-actions { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; margin-top: 10px; }
.pc-connect-status { font-size: 12.5px; }
</style>

<div class="content-box">
  <div class="content-box-main">
    <div class="pc-toolbar">
      {% if curSection != 'settings' %}
      <a class="btn btn-warning" id="pc-btn-setup-account" href="/ui/proxycheap/index/settings" style="display:none;"><i class="fa fa-key"></i> Connect Account</a>
      {% endif %}
      <button class="btn btn-primary" id="pc-btn-sync"><i class="fa fa-refresh"></i> Sync Proxy-Cheap Account</button>
      <button class="btn btn-default" id="pc-btn-whitelist"><i class="fa fa-shield"></i> Whitelist Router WAN IP</button>
      <button class="btn btn-default" id="pc-btn-health"><i class="fa fa-heartbeat"></i> Check Proxy Health</button>
      <span class="pc-badge pc-badge-info" id="pc-provider-badge" title="Active proxy provider">Proxy-Cheap</span>
      {% if stealthTunnelsInstalled %}
      <button class="btn btn-info" id="pc-btn-sync-stealthtunnels"><i class="fa fa-exchange"></i> Sync to Stealth Tunnels</button>
      {% endif %}
      <button class="btn btn-success" id="pc-btn-apply"><i class="fa fa-check"></i> Apply &amp; Reload</button>
      <span id="pc-status-msg" class="text-muted"></span>
    </div>

    {% if curSection == 'overview' %}
    <div class="pc-cards">
      <div class="pc-card">
        <div class="pc-card-label">Daemon / Xray</div>
        <div class="pc-card-value" id="pc-card-daemon">-</div>
      </div>
      <div class="pc-card">
        <div class="pc-card-label">Account Balance</div>
        <div class="pc-card-value" id="pc-card-balance">-</div>
        <div id="pc-card-auth" style="margin-top:6px;font-size:12px;"></div>
      </div>
      <div class="pc-card">
        <div class="pc-card-label">Proxies (Healthy / Total)</div>
        <div class="pc-card-value" id="pc-card-proxies">-</div>
      </div>
      <div class="pc-card">
        <div class="pc-card-label">os-stealth-tunnels</div>
        <div class="pc-card-value" id="pc-card-stealthtunnels">{% if stealthTunnelsInstalled %}<span class="pc-badge pc-badge-ok">Installed</span>{% else %}<span class="pc-badge pc-badge-info">Standalone</span>{% endif %}</div>
      </div>
    </div>
    <div class="alert alert-info">
      <strong>Mode:</strong> Proxy-Cheap provides SOCKS5 and HTTP CONNECT upstreams. Enable <em>Transparent PF Redirect</em> in Account &amp; Settings to route LAN/VLAN/Alias traffic through dedicated Xray-core, or keep it OFF for local SOCKS5/HTTP proxy ports and/or <code>os-stealth-tunnels</code> Exit Node sync.
    </div>
    {% endif %}

    {% if curSection == 'proxies' %}
    <h4>Proxy List</h4>
    <div class="pc-table-wrap">
    <table id="grid-proxies" class="table table-condensed table-hover table-striped" data-editDialog="dialogProxy" data-editAlert="pcProxyAlert">
      <thead>
        <tr>
          <th data-column-id="enabled" data-type="string" data-formatter="rowtoggle" data-width="5em">On</th>
          <th data-column-id="name" data-type="string">Name</th>
          <th data-column-id="protocol" data-type="string" data-width="7em">Proto</th>
          <th data-column-id="host" data-type="string">Host</th>
          <th data-column-id="port" data-type="numeric" data-width="6em">Port</th>
          <th data-column-id="healthy" data-formatter="health" data-width="9em">Health</th>
          <th data-column-id="exit_ip" data-type="string">Exit IP</th>
          <th data-column-id="is_default" data-formatter="defaultbadge" data-width="7em">Default</th>
          <th data-column-id="commands" data-formatter="commands" data-sortable="false" data-width="14em">Actions</th>
        </tr>
      </thead>
      <tbody></tbody>
      <tfoot>
        <tr>
          <td></td>
          <td>
            <button data-action="add" type="button" class="btn btn-xs btn-primary"><span class="fa fa-plus"></span> Add Manual Proxy</button>
          </td>
        </tr>
      </tfoot>
    </table>
    </div>
    {% endif %}

    {% if curSection == 'routing' %}
    <h4>Source Rules (Interface / CIDR / OPNsense Alias)</h4>
    <div class="pc-table-wrap">
    <table id="grid-sourcerules" class="table table-condensed table-hover table-striped" data-editDialog="dialogSourceRule">
      <thead>
        <tr>
          <th data-column-id="enabled" data-formatter="rowtoggle" data-width="5em">On</th>
          <th data-column-id="priority" data-type="numeric" data-width="6em">Prio</th>
          <th data-column-id="name">Name</th>
          <th data-column-id="match_type" data-width="8em">Match</th>
          <th data-column-id="source_value">Source</th>
          <th data-column-id="action" data-width="8em">Action</th>
          <th data-column-id="commands" data-formatter="commands" data-sortable="false" data-width="7em">Edit</th>
        </tr>
      </thead>
      <tbody></tbody>
      <tfoot>
        <tr><td></td><td><button data-action="add" type="button" class="btn btn-xs btn-primary"><span class="fa fa-plus"></span> Add Source Rule</button></td></tr>
      </tfoot>
    </table>
    </div>

    <hr/>
    <h4>Routing Profiles (Destination Split Routing)</h4>
    <div class="pc-table-wrap">
    <table id="grid-routingprofiles" class="table table-condensed table-hover table-striped" data-editDialog="dialogRoutingProfile">
      <thead>
        <tr>
          <th data-column-id="enabled" data-formatter="rowtoggle" data-width="5em">On</th>
          <th data-column-id="name">Profile</th>
          <th data-column-id="rule_count" data-width="6em">Rules</th>
          <th data-column-id="default_action" data-width="10em">Default</th>
          <th data-column-id="commands" data-formatter="commands" data-sortable="false" data-width="7em">Edit</th>
        </tr>
      </thead>
      <tbody></tbody>
      <tfoot>
        <tr><td></td><td><button data-action="add" type="button" class="btn btn-xs btn-primary"><span class="fa fa-plus"></span> Add Profile</button></td></tr>
      </tfoot>
    </table>
    </div>

    <hr/>
    <h4>Custom &amp; Subscribed Routing Lists</h4>
    <div class="pc-toolbar">
      <button class="btn btn-xs btn-default" id="pc-btn-sync-lists"><i class="fa fa-refresh"></i> Sync All Lists</button>
      <button class="btn btn-xs btn-info" id="pc-btn-browse-presets"><i class="fa fa-list"></i> Browse Preset Lists</button>
    </div>
    <div class="pc-table-wrap">
    <table id="grid-routinglists" class="table table-condensed table-hover table-striped" data-editDialog="dialogRoutingList">
      <thead>
        <tr>
          <th data-column-id="enabled" data-formatter="rowtoggle" data-width="5em">On</th>
          <th data-column-id="name">Name</th>
          <th data-column-id="tag">Tag</th>
          <th data-column-id="source_type" data-width="8em">Source</th>
          <th data-column-id="entry_count" data-width="6em">Entries</th>
          <th data-column-id="commands" data-formatter="commands" data-sortable="false" data-width="7em">Edit</th>
        </tr>
      </thead>
      <tbody></tbody>
      <tfoot>
        <tr><td></td><td><button data-action="add" type="button" class="btn btn-xs btn-primary"><span class="fa fa-plus"></span> Add List</button></td></tr>
      </tfoot>
    </table>
    </div>
    <div id="pc-presets-modal" class="modal fade" tabindex="-1" role="dialog">
      <div class="modal-dialog modal-lg" role="document">
        <div class="modal-content">
          <div class="modal-header">
            <button type="button" class="close" data-dismiss="modal">&times;</button>
            <h4 class="modal-title">Preset Rule &amp; GeoIP Lists</h4>
          </div>
          <div class="modal-body" style="max-height:420px; overflow:auto;">
            <table class="table table-condensed table-striped">
              <thead><tr><th>Ref</th><th>Name</th><th>Kind</th><th>Default Policy</th></tr></thead>
              <tbody id="pc-presets-tbody"><tr><td colspan="4">Loading...</td></tr></tbody>
            </table>
          </div>
        </div>
      </div>
    </div>
    {% endif %}

    {% if curSection == 'settings' %}
    <div id="pc-quick-connect" class="pc-connect-card">
      <div class="pc-connect-hdr">
        <div class="pc-connect-title">
          <i class="fa fa-plug"></i>
          <span>Quick Connect Proxy-Cheap Account</span>
          <span id="pc-qc-badge"><span class="pc-badge pc-badge-info">Checking...</span></span>
        </div>
        <button type="button" id="pc-qc-toggle" class="btn btn-xs btn-default" style="display:none;">
          <i class="fa fa-exchange"></i> Reconnect / Switch Auth
        </button>
      </div>
      <div id="pc-qc-body" class="pc-connect-body">
        <div class="pc-connect-tabs" role="tablist" aria-label="Authentication method">
          <button type="button" class="pc-connect-tab active" data-mode="api_key"><i class="fa fa-key"></i> API Key + Secret (Recommended)</button>
          <button type="button" class="pc-connect-tab" data-mode="session_token"><i class="fa fa-chrome"></i> Session JWT (Browser Cookie)</button>
        </div>

        <div id="pc-qc-pane-api">
          <div style="display:flex;flex-wrap:wrap;align-items:center;gap:8px;margin-bottom:8px;">
            <a class="btn btn-xs btn-info" href="https://app.proxy-cheap.com/api-keys" target="_blank" rel="noopener"><i class="fa fa-external-link"></i> Open Proxy-Cheap API Keys</a>
            <span class="pc-connect-hint" style="margin:0;">Full plugin access with no ~30-day expiry.</span>
          </div>
          <div class="pc-connect-grid">
            <div class="pc-connect-field">
              <label for="pc-qc-api-key">API Key</label>
              <input id="pc-qc-api-key" type="text" class="form-control input-sm" autocomplete="off" placeholder="Paste API Key" />
            </div>
            <div class="pc-connect-field">
              <label for="pc-qc-api-secret">API Secret</label>
              <input id="pc-qc-api-secret" type="password" class="form-control input-sm" autocomplete="new-password" placeholder="Paste API Secret" />
            </div>
          </div>
        </div>

        <div id="pc-qc-pane-jwt" style="display:none;">
          <div style="display:flex;flex-wrap:wrap;align-items:center;gap:8px;margin-bottom:6px;">
            <a class="btn btn-xs btn-info" href="https://app.proxy-cheap.com/" target="_blank" rel="noopener"><i class="fa fa-external-link"></i> Open Proxy-Cheap Dashboard</a>
            <span class="pc-connect-hint" style="margin:0;">After signing in, open DevTools &rarr; <strong>Application &rarr; Cookies &rarr; JWTproduction</strong> and paste below.</span>
          </div>
          <div class="pc-connect-field">
            <label for="pc-qc-jwt">Session JWT or Cookie Header</label>
            <input id="pc-qc-jwt" type="password" class="form-control input-sm" autocomplete="new-password" placeholder="Paste raw JWT, Bearer ..., JWTproduction=..., or full Cookie: header" />
            <div id="pc-qc-jwt-preview" style="margin-top:6px;"></div>
          </div>
        </div>

        <div class="pc-connect-actions">
          <button type="button" id="pc-qc-connect" class="btn btn-sm btn-success"><i class="fa fa-plug"></i> Connect &amp; Sync</button>
          <label style="margin:0;font-size:12px;font-weight:normal;display:inline-flex;align-items:center;gap:5px;cursor:pointer;">
            <input type="checkbox" id="pc-qc-enable" checked /> Enable Proxy-Cheap service
          </label>
          <span id="pc-qc-msg" class="pc-connect-status text-muted"></span>
        </div>
      </div>
    </div>

    {{ partial("layout_partials/base_form", ['fields': generalForm, 'id': 'frm_general']) }}
    <p class="text-muted" style="margin-top: 8px;"><strong id="pc-provider-name">Proxy-Cheap</strong> &mdash; <span id="pc-provider-help">Provider-specific credentials and actions come from the daemon provider registry.</span></p>
    <div class="pc-toolbar" style="margin-top: 14px; padding-top: 12px; border-top: 1px solid rgba(148, 163, 184, 0.2);">
      <button class="btn btn-primary" id="pc-btn-save-general"><i class="fa fa-save"></i> Save Settings</button>
      <button class="btn btn-success" id="pc-btn-connect-sync"><i class="fa fa-plug"></i> Save, Test &amp; Sync</button>
      <button class="btn btn-default" id="pc-btn-test-auth"><i class="fa fa-key"></i> Test Login &amp; Balance</button>
      <button class="btn btn-default" id="pc-btn-bootstrap"><i class="fa fa-download"></i> Install / Update Xray-core</button>
    </div>
    {% endif %}

    {% if curSection == 'diagnostics' %}
    <h4>PF Anchor Rules (<code>pfctl -a proxycheap</code>)</h4>
    <button class="btn btn-xs btn-default" id="pc-btn-refresh-pf"><i class="fa fa-refresh"></i> Refresh PF Rules</button>
    <div class="pc-log" id="pc-pf-rules" style="margin-top:8px;">Loading...</div>
    <hr/>
    <h4>Dedicated Xray Logs</h4>
    <button class="btn btn-xs btn-default" id="pc-btn-refresh-logs"><i class="fa fa-refresh"></i> Refresh Logs</button>
    <div class="pc-log" id="pc-xray-logs" style="margin-top:8px;">Loading...</div>
    {% endif %}
  </div>
</div>

{{ partial("layout_partials/base_dialog", ['fields': dialogProxy, 'id': 'dialogProxy', 'label': 'Edit Upstream Proxy']) }}
{{ partial("layout_partials/base_dialog", ['fields': dialogSourceRule, 'id': 'dialogSourceRule', 'label': 'Edit Source Rule']) }}
{{ partial("layout_partials/base_dialog", ['fields': dialogRoutingProfile, 'id': 'dialogRoutingProfile', 'label': 'Edit Routing Profile']) }}
{{ partial("layout_partials/base_dialog", ['fields': dialogRoutingList, 'id': 'dialogRoutingList', 'label': 'Edit Routing List']) }}

<script>
$(document).ready(function () {
  function setMsg(txt) { $('#pc-status-msg').text(txt); }

  function extractJwt(raw) {
    const trimmed = String(raw || '').trim().replace(/^["']+|["']+$/g, '').trim();
    if (!trimmed) return '';
    const jwtPat = '[A-Za-z0-9_-]+\\.[A-Za-z0-9_-]+\\.[A-Za-z0-9_-]+';
    let m = trimmed.match(new RegExp('(?:JWTproduction|JWTstaging|JWTlocal)=(' + jwtPat + ')', 'i'));
    if (m) return m[1];
    m = trimmed.match(new RegExp('^(?:Authorization:\\s*)?Bearer\\s+["\']?(' + jwtPat + ')["\']?$', 'i'));
    if (m) return m[1];
    if (new RegExp('^' + jwtPat + '$').test(trimmed)) return trimmed;
    return trimmed;
  }

  function decodeJwtExp(jwt) {
    const clean = extractJwt(jwt);
    const parts = clean.split('.');
    if (parts.length !== 3) return null;
    try {
      let b64 = parts[1].replace(/-/g, '+').replace(/_/g, '/');
      while (b64.length % 4) b64 += '=';
      const obj = JSON.parse(atob(b64));
      return (obj && typeof obj.exp === 'number') ? obj.exp : null;
    } catch (e) {
      return null;
    }
  }

  function formatJwtExpiryBadge(exp) {
    if (!exp) return '';
    const now = Math.floor(Date.now() / 1000);
    const diffDays = Math.floor((exp - now) / 86400);
    const dt = new Date(exp * 1000).toISOString().slice(0, 10);
    if (exp <= now) {
      return '<span class="pc-badge pc-badge-err">JWT Expired (' + dt + ')</span>';
    }
    if (diffDays <= 3) {
      return '<span class="pc-badge pc-badge-warn">Session JWT &middot; Expires soon (' + dt + ', ' + Math.max(0, diffDays) + 'd left)</span>';
    }
    return '<span class="pc-badge pc-badge-ok">Session JWT &middot; ' + diffDays + 'd left (' + dt + ')</span>';
  }

  function renderAuthBadge(account, fallbackStatus, targetSelector) {
    const $el = $(targetSelector || '#pc-card-auth');
    if (!$el.length) return;
    if (account && account.auth_method === 'api-key') {
      const bal = account.balance != null ? (' &middot; $' + Number(account.balance).toFixed(2)) : '';
      $el.html('<span class="pc-badge pc-badge-ok">API Key' + bal + '</span>');
      return;
    }
    if (account && account.auth_method === 'session-token') {
      $el.html(account.session_expires_at ? formatJwtExpiryBadge(account.session_expires_at) : '<span class="pc-badge pc-badge-info">Session JWT</span>');
      return;
    }
    if (fallbackStatus) {
      if (fallbackStatus.auth_mode === 'session_token' && fallbackStatus.has_session_token) {
        $el.html(fallbackStatus.session_expires_at ? formatJwtExpiryBadge(fallbackStatus.session_expires_at) : '<span class="pc-badge pc-badge-info">Session JWT</span>');
      } else if (fallbackStatus.has_api_key) {
        $el.html('<span class="pc-badge pc-badge-ok">API Key</span>');
      } else if (fallbackStatus.has_session_token) {
        $el.html(fallbackStatus.session_expires_at ? formatJwtExpiryBadge(fallbackStatus.session_expires_at) : '<span class="pc-badge pc-badge-info">Session JWT</span>');
      } else {
        const label = targetSelector === '#pc-qc-badge' ? 'Not configured' : 'Not configured &rarr; Set up';
        $el.html(targetSelector === '#pc-qc-badge'
          ? '<span class="pc-badge pc-badge-warn">' + label + '</span>'
          : '<a href="/ui/proxycheap/index/settings" class="pc-badge pc-badge-warn" style="text-decoration:none;">' + label + '</a>');
      }
    }
  }

  let pcQcManualToggle = false;

  // Provider registry state. Anything not yet loaded counts as supported, so a
  // daemon hiccup never hides an action that actually works; unsupported calls
  // still fail loudly in the daemon.
  let pcProvider = { id: '', name: 'Proxy-Cheap', capabilities: {} };
  function pcCap(name) {
    if (!pcProvider.id || !pcProvider.capabilities) return true;
    return pcProvider.capabilities[name] !== false;
  }

  function applyProviderCapabilities() {
    const whitelistCap = pcCap('whitelist_ip');
    const configured = !$('#pc-btn-sync').prop('disabled');
    $('#pc-btn-whitelist')
      .prop('disabled', !configured || !whitelistCap)
      .attr('title', whitelistCap ? '' : pcProvider.name + ' does not support IP whitelisting');
    $('#pc-btn-sync').html('<i class="fa fa-refresh"></i> Sync ' + pcProvider.name + ' Account');
    if ($('#grid-proxies').length) {
      $('#grid-proxies').bootgrid('reload');
    }
  }

  function loadProviderRegistry() {
    ajaxGet('/api/proxycheap/general/providers', {}, function (d) {
      if (!d || !Array.isArray(d.providers) || d.providers.length === 0) return;
      const wanted = d.active || d.configured || d.providers[0].id;
      const active = d.providers.find(function (p) { return p.id === wanted; }) || d.providers[0];
      if (!active) return;
      pcProvider = {
        id: active.id,
        name: active.display_name || active.id,
        capabilities: active.capabilities || {}
      };
      $('#pc-provider-badge').text(pcProvider.name);
      if ($('#pc-provider-name').length) $('#pc-provider-name').text(pcProvider.name);
      if ($('#pc-provider-help').length) $('#pc-provider-help').text(active.credentials_help || '');
      applyProviderCapabilities();
    });
  }

  function refreshToolbarAccountState() {
    ajaxGet('/api/proxycheap/general/account_status', {}, function (st) {
      const configured = !!(st && (st.has_api_key || st.has_session_token));
      const tip = configured ? '' : 'Configure API Key or Session JWT in Account & Settings first';
      $('#pc-btn-sync').prop('disabled', !configured).attr('title', tip);
      $('#pc-btn-whitelist').prop('disabled', !configured || !pcCap('whitelist_ip')).attr('title', !configured ? tip : '');
      if ($('#pc-btn-setup-account').length) {
        $('#pc-btn-setup-account').toggle(!configured);
      }
      if ($('#pc-card-auth').length) {
        renderAuthBadge(st && st.account, st, '#pc-card-auth');
      }
      if ($('#pc-quick-connect').length) {
        renderAuthBadge(st && st.account, st, '#pc-qc-badge');
        $('#pc-qc-toggle').toggle(configured);
        if (!pcQcManualToggle) {
          $('#pc-qc-body').toggle(!configured);
        }
      }
    });
  }

  function loadOverview() {
    if (!$('#pc-card-daemon').length) return;
    ajaxGet('/api/proxycheap/service/stats', {}, function (data) {
      if (!data) return;
      $('#pc-card-daemon').html(data.xray_running
        ? '<span class="pc-badge pc-badge-ok">Running</span>'
        : '<span class="pc-badge pc-badge-err">Stopped</span>');
      const bal = data.account && data.account.balance != null ? ('$' + Number(data.account.balance).toFixed(2)) : '-';
      $('#pc-card-balance').text(bal);
      const total = data.proxy_total || 0;
      $('#pc-card-proxies').text((data.proxy_healthy || 0) + ' / ' + total);
      $('#pc-btn-health').prop('disabled', total === 0).attr('title', total === 0 ? 'No upstream proxies configured yet' : '');
      if (data.account && data.account.auth_method) {
        renderAuthBadge(data.account, null);
      } else {
        ajaxGet('/api/proxycheap/general/account_status', {}, function (st) {
          renderAuthBadge(st && st.account, st);
        });
      }
    });
  }

  refreshToolbarAccountState();
  loadProviderRegistry();

  function loadDiagnostics() {
    if (!$('#pc-pf-rules').length) return;
    ajaxGet('/api/proxycheap/service/pf_rules', {}, function (d) {
      $('#pc-pf-rules').text((d && d.rules) ? d.rules : 'No rules loaded.');
    });
    ajaxGet('/api/proxycheap/service/logs?target=xray&lines=120', {}, function (d) {
      $('#pc-xray-logs').text((d && d.logs) ? d.logs : 'No logs yet.');
    });
  }

  $('#pc-btn-sync').click(function () {
    setMsg('Syncing Proxy-Cheap account...');
    ajaxCall('/api/proxycheap/general/sync_account', {}, function (d) {
      setMsg(d && d.ok ? 'Account synced.' : ('Sync failed: ' + (d && d.error || 'unknown')));
      loadOverview();
      if ($('#grid-proxies').length) $('#grid-proxies').bootgrid('reload');
    });
  });

  $('#pc-btn-whitelist').click(function () {
    setMsg('Whitelisting router WAN IP...');
    ajaxCall('/api/proxycheap/general/whitelist_wan', { uuid: 'all' }, function (d) {
      setMsg(d && d.ok ? ('Whitelisted WAN IP: ' + (d.wan_ip || '')) : ('Whitelist error: ' + (d && d.error || 'check logs')));
    });
  });

  $('#pc-btn-health').click(function () {
    setMsg('Probing upstream proxies...');
    ajaxCall('/api/proxycheap/proxy/check_all', {}, function () {
      setMsg('Healthchecks complete.');
      loadOverview();
      if ($('#grid-proxies').length) $('#grid-proxies').bootgrid('reload');
    });
  });

  $('#pc-btn-sync-stealthtunnels').click(function () {
    setMsg('Syncing to os-stealth-tunnels Exit Nodes...');
    ajaxCall('/api/proxycheap/general/sync_stealth_tunnels', {}, function (d) {
      setMsg(d && d.ok ? ('Synced to Stealth Tunnels (+' + d.added + '/~' + d.updated + ')') : ('Sync failed: ' + (d && d.message || 'error')));
    });
  });

  $('#pc-btn-apply').click(function () {
    setMsg('Applying & reloading...');
    ajaxCall('/api/proxycheap/service/reconfigure', {}, function (d) {
      setMsg(d && d.ok ? 'Applied.' : ('Error: ' + (d && (d.xray_error || d.error) || 'check diagnostics')));
      loadOverview();
      loadDiagnostics();
    });
  });

  if ($('#frm_general').length) {
    function updateJwtPreview() {
      const $tok = $('#general\\.session_token');
      const $prev = $('#pc-jwt-preview');
      if (!$tok.length || !$prev.length) return;
      const raw = $tok.val() || '';
      const clean = extractJwt(raw);
      if (raw && clean && clean !== raw) {
        $tok.val(clean);
      }
      if (!clean) {
        $prev.html('');
        return;
      }
      const exp = decodeJwtExp(clean);
      if (!exp) {
        $prev.html('<span class="pc-badge pc-badge-warn">Not a recognizable JWT (will send as Bearer)</span>');
        return;
      }
      $prev.html(formatJwtExpiryBadge(exp));
    }

    function updateAuthModeUI() {
      const mode = $('#general\\.auth_mode').val() || 'api_key';
      const isSession = (mode === 'session_token');
      $('#general\\.api_key').closest('tr').toggle(!isSession);
      $('#general\\.api_secret').closest('tr').toggle(!isSession);
      $('#general\\.session_token').closest('tr').toggle(isSession);
      let $guide = $('#pc-auth-guide');
      if (!$guide.length) {
        $guide = $('<tr id="pc-auth-guide"><td colspan="3" style="padding:6px 12px;"></td></tr>');
        $('#general\\.auth_mode').closest('tr').after($guide);
      }
      const $td = $guide.find('td');
      if (isSession) {
        $td.html('<div class="alert alert-info" style="margin:0;padding:8px 12px;font-size:12px;">'
          + '<strong>Session JWT login (same cookie as the Chrome extension):</strong> '
          + '1) Sign in at <a href="https://app.proxy-cheap.com" target="_blank" rel="noopener">app.proxy-cheap.com</a>. '
          + '2) Open DevTools &rarr; Application &rarr; Cookies &rarr; copy <code>JWTproduction</code> (or paste a full <code>Cookie:</code> / <code>Authorization: Bearer</code> header below; it will be extracted automatically).'
          + '</div>');
        updateJwtPreview();
      } else {
        $td.html('<div class="alert alert-success" style="margin:0;padding:8px 12px;font-size:12px;">'
          + '<strong>Recommended for routers:</strong> Create a permanent API Key + Secret at '
          + '<a href="https://app.proxy-cheap.com/api-keys" target="_blank" rel="noopener">https://app.proxy-cheap.com/api-keys</a> '
          + '(does not expire like browser session cookies).'
          + '</div>');
      }
    }

    mapDataToFormUI({'frm_general': '/api/proxycheap/general/get'}).done(function () {
      formatTokenizersUI();
      $('.selectpicker').selectpicker('refresh');
      if ($('#general\\.session_token').length && !$('#pc-jwt-preview').length) {
        $('#general\\.session_token').after('<div id="pc-jwt-preview" style="margin-top:5px;"></div>');
      }
      $('#general\\.auth_mode').off('change.pcauth').on('change.pcauth', updateAuthModeUI);
      $('#general\\.session_token').off('change.pcjwt blur.pcjwt paste.pcjwt')
        .on('change.pcjwt blur.pcjwt', updateJwtPreview)
        .on('paste.pcjwt', function () { setTimeout(updateJwtPreview, 0); });
      updateAuthModeUI();
      updateJwtPreview();
      // Add clickable interface chips next to capture_interfaces
      ajaxGet('/api/proxycheap/general/interfaces', {}, function (d) {
        const $inp = $('#general\\.capture_interfaces');
        if (!$inp.length || !d || !Array.isArray(d.interfaces)) return;
        const $chips = $('<div class="pc-chips"></div>');
        d.interfaces.forEach(function (it) {
          $('<span class="pc-chip"></span>').text(it.label).attr('title', 'Toggle ' + it.key).click(function () {
            const cur = ($inp.val() || '').split(',').map(function (s) { return s.trim(); }).filter(Boolean);
            const idx = cur.indexOf(it.key);
            if (idx >= 0) cur.splice(idx, 1); else cur.push(it.key);
            $inp.val(cur.join(','));
          }).appendTo($chips);
        });
        $inp.after($chips);
      });
    });
    $('#pc-btn-save-general').click(function () {
      if ($('#general\\.session_token').length) {
        $('#general\\.session_token').val(extractJwt($('#general\\.session_token').val()));
        updateJwtPreview();
      }
      saveFormToEndpoint('/api/proxycheap/general/set', 'frm_general', function () {
        setMsg('Settings saved.');
        refreshToolbarAccountState();
      });
    });
    function runConnectAndSync($statusEl) {
      const show = function (msg, cls) {
        setMsg(msg);
        if ($statusEl && $statusEl.length) {
          $statusEl.text(msg).removeClass('text-muted text-success text-danger text-warning').addClass(cls || 'text-muted');
        }
      };
      if ($('#general\\.session_token').length) {
        $('#general\\.session_token').val(extractJwt($('#general\\.session_token').val()));
        updateJwtPreview();
      }
      show('Saving credentials...', 'text-muted');
      saveFormToEndpoint('/api/proxycheap/general/set', 'frm_general', function () {
        show('Testing login...', 'text-muted');
        ajaxCall('/api/proxycheap/general/test_auth', {}, function (d) {
          if (!d || !d.ok) {
            show('Auth failed: ' + (d && d.error || 'invalid credentials'), 'text-danger');
            refreshToolbarAccountState();
            return;
          }
          const bal = d.balance != null ? ('$' + Number(d.balance).toFixed(2)) : '?';
          show('Auth OK (' + d.auth_method + ', balance ' + bal + '). Syncing proxies...', 'text-muted');
          ajaxCall('/api/proxycheap/general/sync_account', {}, function (s) {
            pcQcManualToggle = false;
            refreshToolbarAccountState();
            if (s && s.ok) {
              const cnt = (s.proxy_count != null) ? s.proxy_count : '?';
              show('Connected (' + d.auth_method + '), balance ' + bal + ', synced ' + cnt + ' proxies.', 'text-success');
              loadOverview();
            } else {
              show('Auth OK (' + bal + '), but sync failed: ' + (s && s.error || 'unknown'), 'text-warning');
            }
          });
        });
      });
    }

    let pcQcMode = 'api_key';
    function setQcMode(mode) {
      pcQcMode = (mode === 'session_token') ? 'session_token' : 'api_key';
      $('.pc-connect-tab').removeClass('active');
      $('.pc-connect-tab[data-mode="' + pcQcMode + '"]').addClass('active');
      $('#pc-qc-pane-api').toggle(pcQcMode === 'api_key');
      $('#pc-qc-pane-jwt').toggle(pcQcMode === 'session_token');
    }

    function updateQcJwtPreview() {
      const $inp = $('#pc-qc-jwt');
      const $prev = $('#pc-qc-jwt-preview');
      if (!$inp.length || !$prev.length) return;
      const raw = $inp.val() || '';
      const clean = extractJwt(raw);
      if (raw && clean && clean !== raw) {
        $inp.val(clean);
      }
      if (!clean) {
        $prev.html('');
        return;
      }
      const exp = decodeJwtExp(clean);
      $prev.html(exp
        ? formatJwtExpiryBadge(exp)
        : '<span class="pc-badge pc-badge-warn">Not a recognizable JWT (will send as Bearer)</span>');
    }

    $('#pc-qc-toggle').click(function () {
      pcQcManualToggle = true;
      $('#pc-qc-body').slideToggle(150);
    });
    $('.pc-connect-tab').click(function () {
      setQcMode($(this).data('mode'));
    });
    $('#pc-qc-jwt').on('input change blur', updateQcJwtPreview).on('paste', function () {
      setTimeout(updateQcJwtPreview, 0);
    });
    $('#pc-qc-connect').click(function () {
      const $msg = $('#pc-qc-msg');
      $('#general\\.auth_mode').val(pcQcMode);
      if ($('#general\\.auth_mode').hasClass('selectpicker')) {
        $('#general\\.auth_mode').selectpicker('refresh');
      }
      if (pcQcMode === 'session_token') {
        const tok = extractJwt($('#pc-qc-jwt').val());
        if (!tok) {
          $msg.text('Paste a Proxy-Cheap Session JWT first.').removeClass('text-muted text-success').addClass('text-danger');
          return;
        }
        $('#general\\.session_token').val(tok);
        updateJwtPreview();
      } else {
        const key = ($('#pc-qc-api-key').val() || '').trim();
        const sec = ($('#pc-qc-api-secret').val() || '').trim();
        if (!key || !sec) {
          $msg.text('Enter both API Key and API Secret.').removeClass('text-muted text-success').addClass('text-danger');
          return;
        }
        $('#general\\.api_key').val(key);
        $('#general\\.api_secret').val(sec);
      }
      if ($('#pc-qc-enable').prop('checked')) {
        $('#general\\.enabled').prop('checked', true);
      }
      updateAuthModeUI();
      runConnectAndSync($msg);
    });

    $('#pc-btn-connect-sync').click(function () {
      runConnectAndSync($('#pc-qc-msg'));
    });
    $('#pc-btn-test-auth').click(function () {
      setMsg('Testing login...');
      ajaxCall('/api/proxycheap/general/test_auth', {}, function (d) {
        if (d && d.ok) {
          setMsg('Auth OK (' + d.auth_method + '), balance: $' + (d.balance != null ? Number(d.balance).toFixed(2) : '?'));
        } else {
          setMsg('Auth failed: ' + (d && d.error || 'invalid credentials'));
        }
      });
    });
    $('#pc-btn-bootstrap').click(function () {
      setMsg('Installing / updating xray-core...');
      ajaxCall('/api/proxycheap/service/bootstrap', {}, function (d) {
        setMsg(d && d.ok ? ('xray-core: ' + (d.xray || 'ok')) : ('Bootstrap failed: ' + (d && d.error || 'check logs')));
      });
    });
  }

  if ($('#grid-proxies').length) {
    $('#grid-proxies').UIBootgrid({
      search: '/api/proxycheap/proxy/search',
      get: '/api/proxycheap/proxy/get/',
      set: '/api/proxycheap/proxy/set/',
      add: '/api/proxycheap/proxy/add/',
      del: '/api/proxycheap/proxy/del/',
      toggle: '/api/proxycheap/proxy/toggle/',
      options: {
        formatters: {
          health: function (col, row) {
            if (row.healthy === '1') return '<span class="pc-badge pc-badge-ok">UP' + (row.latency_ms ? ' ' + row.latency_ms + 'ms' : '') + '</span>';
            if (row.healthy === '0') return '<span class="pc-badge pc-badge-err">DOWN</span>';
            return '<span class="pc-badge pc-badge-info">?</span>';
          },
          defaultbadge: function (col, row) {
            return row.is_default === '1' ? '<span class="pc-badge pc-badge-ok">Default</span>' : '';
          },
          commands: function (col, row) {
            const nextProto = (String(row.protocol || '').toLowerCase() === 'http') ? 'SOCKS5' : 'HTTP';
            let html = '<button type="button" class="btn btn-xs btn-default pc-act-default" data-row-id="' + row.uuid + '" title="Set as Default"><span class="fa fa-star"></span></button> '
              + '<button type="button" class="btn btn-xs btn-default pc-act-test" data-row-id="' + row.uuid + '" title="Test Probe"><span class="fa fa-heartbeat"></span></button> ';
            if (pcCap('change_protocol')) {
              html += '<button type="button" class="btn btn-xs btn-default pc-act-proto" data-row-id="' + row.uuid + '" data-proto="' + nextProto + '" title="Switch to ' + nextProto + '"><span class="fa fa-exchange"></span></button> ';
            }
            if (pcCap('whitelist_ip')) {
              html += '<button type="button" class="btn btn-xs btn-default pc-act-wl" data-row-id="' + row.uuid + '" title="Whitelist Router WAN IP"><span class="fa fa-shield"></span></button> ';
            }
            if (pcCap('rotate_ip')) {
              html += '<button type="button" class="btn btn-xs btn-default pc-act-rotate" data-row-id="' + row.uuid + '" title="Rotate IP (Mobile)"><span class="fa fa-random"></span></button> ';
            }
            html += '<button type="button" class="btn btn-xs btn-default command-edit" data-row-id="' + row.uuid + '"><span class="fa fa-pencil"></span></button> '
              + '<button type="button" class="btn btn-xs btn-default command-delete" data-row-id="' + row.uuid + '"><span class="fa fa-trash-o"></span></button>';
            return html;
          }
        }
      }
    }).on('loaded.rs.jquery.bootgrid', function () {
      $('.pc-act-default').off('click').on('click', function () {
        const id = $(this).data('row-id');
        ajaxCall('/api/proxycheap/proxy/set_default/' + id, {}, function () {
          $('#grid-proxies').bootgrid('reload');
          setMsg('Default proxy updated. Click Apply & Reload.');
        });
      });
      $('.pc-act-test').off('click').on('click', function () {
        const id = $(this).data('row-id');
        ajaxCall('/api/proxycheap/proxy/test/' + id, {}, function () {
          $('#grid-proxies').bootgrid('reload');
        });
      });
      $('.pc-act-proto').off('click').on('click', function () {
        const id = $(this).data('row-id');
        const proto = $(this).data('proto');
        setMsg('Switching protocol to ' + proto + '...');
        ajaxCall('/api/proxycheap/proxy/change_protocol/' + id, { protocol: proto }, function (d) {
          setMsg(d && d.ok ? ('Switched to ' + proto + '. Sync account to refresh ports.') : ('Protocol switch failed: ' + (d && d.error || 'error')));
        });
      });
      $('.pc-act-wl').off('click').on('click', function () {
        const id = $(this).data('row-id');
        setMsg('Whitelisting router WAN IP...');
        ajaxCall('/api/proxycheap/proxy/whitelist_ip/' + id, {}, function (d) {
          setMsg(d && d.ok ? ('Whitelisted WAN IP: ' + (d.wan_ip || '')) : ('Whitelist failed: ' + (d && d.error || 'error')));
        });
      });
      $('.pc-act-rotate').off('click').on('click', function () {
        const id = $(this).data('row-id');
        ajaxCall('/api/proxycheap/proxy/rotate_ip/' + id, {}, function (d) {
          setMsg(d && d.ok ? 'IP rotation requested.' : ('Rotate failed: ' + (d && d.error || 'error')));
        });
      });
    });
  }

  if ($('#grid-sourcerules').length) {
    $('#grid-sourcerules').UIBootgrid({
      search: '/api/proxycheap/source_rule/search',
      get: '/api/proxycheap/source_rule/get/',
      set: '/api/proxycheap/source_rule/set/',
      add: '/api/proxycheap/source_rule/add/',
      del: '/api/proxycheap/source_rule/del/',
      toggle: '/api/proxycheap/source_rule/toggle/',
    });
  }
  if ($('#grid-routingprofiles').length) {
    $('#grid-routingprofiles').UIBootgrid({
      search: '/api/proxycheap/routing_profile/search',
      get: '/api/proxycheap/routing_profile/get/',
      set: '/api/proxycheap/routing_profile/set/',
      add: '/api/proxycheap/routing_profile/add/',
      del: '/api/proxycheap/routing_profile/del/',
      toggle: '/api/proxycheap/routing_profile/toggle/',
    });
  }
  if ($('#grid-routinglists').length) {
    $('#grid-routinglists').UIBootgrid({
      search: '/api/proxycheap/routing_list/search',
      get: '/api/proxycheap/routing_list/get/',
      set: '/api/proxycheap/routing_list/set/',
      add: '/api/proxycheap/routing_list/add/',
      del: '/api/proxycheap/routing_list/del/',
      toggle: '/api/proxycheap/routing_list/toggle/',
    });
  }

  $('#pc-btn-sync-lists').click(function () {
    setMsg('Syncing routing lists...');
    ajaxCall('/api/proxycheap/routing_list/sync_all', {}, function (d) {
      setMsg(d && d.ok ? ('Synced ' + (d.synced || 0) + ' lists.') : ('List sync error: ' + (d && d.error || 'check logs')));
      if ($('#grid-routinglists').length) $('#grid-routinglists').bootgrid('reload');
    });
  });

  $('#pc-btn-browse-presets').click(function () {
    $('#pc-presets-modal').modal('show');
    ajaxGet('/api/proxycheap/service/list_presets', {}, function (d) {
      const $tb = $('#pc-presets-tbody').empty();
      const rows = (d && Array.isArray(d.lists)) ? d.lists : [];
      if (!rows.length) {
        $tb.append('<tr><td colspan="4">No preset lists found.</td></tr>');
        return;
      }
      rows.forEach(function (it) {
        const $tr = $('<tr></tr>');
        $tr.append($('<td><code></code></td>').find('code').text(it.ref).end());
        $tr.append($('<td></td>').text(it.name || it.id));
        $tr.append($('<td></td>').text(it.kind || ''));
        $tr.append($('<td></td>').text(it.default_policy || ''));
        $tb.append($tr);
      });
    });
  });

  // Quick-insert chips for Source Rule source_value (interfaces & aliases)
  $('#dialogSourceRule').on('shown.bs.modal', function () {
    const $src = $('#sourcerule\\.source_value');
    if (!$src.length || $src.data('pc-chips-loaded')) return;
    $src.data('pc-chips-loaded', 1);
    const $chips = $('<div class="pc-chips"></div>');
    $src.after($chips);
    ajaxGet('/api/proxycheap/general/interfaces', {}, function (d) {
      (d && d.interfaces || []).forEach(function (it) {
        $('<span class="pc-chip"></span>').text('if: ' + it.key).click(function () {
          $('#sourcerule\\.match_type').val('interface').selectpicker('refresh');
          $src.val(it.key);
        }).appendTo($chips);
      });
    });
    ajaxGet('/api/proxycheap/general/aliases', {}, function (d) {
      (d && d.aliases || []).forEach(function (al) {
        $('<span class="pc-chip"></span>').text('alias: ' + al.name).click(function () {
          $('#sourcerule\\.match_type').val('alias').selectpicker('refresh');
          $src.val(al.name);
        }).appendTo($chips);
      });
    });
  });

  // Visual rule builder synced with routingprofile.rules_json
  let PC_PROXY_OPTIONS = [];
  function ensureRuleBuilder() {
    const $rj = $('#routingprofile\\.rules_json');
    if (!$rj.length || $('#pc-rule-builder').length) return;
    const $wrap = $('<div id="pc-rule-builder" style="margin-top:8px;"></div>');
    const $list = $('<div id="pc-rule-rows"></div>');
    const $add = $('<button type="button" class="btn btn-xs btn-default"><i class="fa fa-plus"></i> Add Rule</button>');
    $wrap.append($list).append($add);
    $rj.after($wrap);
    function syncToJson() {
      const rules = [];
      $list.find('.pc-rule-row').each(function () {
        const listRef = $(this).find('.pc-r-list').val().trim();
        const action = $(this).find('.pc-r-action').val();
        const proxy = $(this).find('.pc-r-proxy').val();
        if (!listRef) return;
        const obj = { list: listRef, action: action };
        if (listRef === 'manual') {
          obj.entries = $(this).find('.pc-r-entries').val().split(/[\r\n,]+/).map(function (s) { return s.trim(); }).filter(Boolean);
        }
        if (action === 'proxy') obj.proxy = proxy;
        rules.push(obj);
      });
      $rj.val(JSON.stringify(rules));
    }
    function addRow(r) {
      const $row = $('<div class="pc-rule-row"></div>');
      const $l = $('<input type="text" class="form-control pc-r-list" placeholder="ai/openai or manual" />').val(r.list || '');
      const $e = $('<input type="text" class="form-control pc-r-entries" placeholder="example.com, 1.2.3.4" />').val(Array.isArray(r.entries) ? r.entries.join(', ') : '');
      const $a = $('<select class="form-control pc-r-action"><option value="proxy">Proxy</option><option value="direct">Direct</option><option value="block">Block</option></select>').val(r.action || 'proxy');
      const $p = $('<select class="form-control pc-r-proxy"></select>');
      PC_PROXY_OPTIONS.forEach(function (o) { $p.append($('<option></option>').val(o.uuid).text(o.name)); });
      $p.val(r.proxy || r.exit_node || '');
      const $del = $('<button type="button" class="btn btn-xs btn-danger"><i class="fa fa-times"></i></button>').click(function () { $row.remove(); syncToJson(); });
      $row.append($l, $e, $a, $p, $del).appendTo($list);
      $row.find('input,select').on('change input', function () {
        $e.toggle($l.val().trim() === 'manual');
        $p.toggle($a.val() === 'proxy');
        syncToJson();
      });
      $e.toggle($l.val().trim() === 'manual');
      $p.toggle($a.val() === 'proxy');
    }
    $add.click(function () { addRow({ list: '', action: 'proxy' }); });
    $wrap.data('render', function () {
      $list.empty();
      let arr = [];
      try { arr = JSON.parse($rj.val() || '[]'); } catch (e) { arr = []; }
      if (Array.isArray(arr)) arr.forEach(addRow);
    });
  }
  $('#dialogRoutingProfile').on('shown.bs.modal', function () {
    ensureRuleBuilder();
    ajaxGet('/api/proxycheap/proxy/search?rowCount=-1', {}, function (d) {
      PC_PROXY_OPTIONS = (d && Array.isArray(d.rows)) ? d.rows.map(function (r) { return { uuid: r.uuid, name: r.name }; }) : [];
      const fn = $('#pc-rule-builder').data('render');
      if (fn) fn();
    });
  });

  $('#pc-btn-refresh-pf, #pc-btn-refresh-logs').click(loadDiagnostics);
  loadOverview();
  loadDiagnostics();
});
</script>
