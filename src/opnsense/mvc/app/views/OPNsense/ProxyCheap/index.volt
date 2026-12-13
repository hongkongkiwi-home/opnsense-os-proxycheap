{# OPNsense Proxy-Cheap Admin View #}
<style>
.pc-cards { display: grid; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr)); gap: 12px; margin-bottom: 16px; }
.pc-card { border: 1px solid #ddd; border-radius: 6px; padding: 14px; background: #fff; }
.pc-card-label { font-size: 11px; text-transform: uppercase; color: #777; margin-bottom: 4px; }
.pc-card-value { font-size: 20px; font-weight: 600; }
.pc-badge { display: inline-block; padding: 2px 7px; border-radius: 10px; font-size: 11px; font-weight: 600; }
.pc-badge-ok { background: #dff0d8; color: #3c763d; }
.pc-badge-err { background: #f2dede; color: #a94442; }
.pc-badge-info { background: #d9edf7; color: #31708f; }
.pc-log { background: #1e1e1e; color: #d4d4d4; padding: 12px; border-radius: 4px; max-height: 360px; overflow: auto; font-family: monospace; font-size: 12px; white-space: pre-wrap; }
.pc-toolbar { display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 14px; align-items: center; }
.pc-chips { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 6px; }
.pc-chip { cursor: pointer; display: inline-block; padding: 2px 8px; border-radius: 10px; font-size: 11px; background: #eee; border: 1px solid #ccc; }
.pc-chip:hover { background: #e2e8f0; }
.pc-rule-row { display: flex; gap: 6px; margin-bottom: 6px; align-items: center; }
.pc-rule-row input, .pc-rule-row select { font-size: 12px; }
</style>

<div class="content-box">
  <div class="content-box-main">
    <div class="pc-toolbar">
      <button class="btn btn-primary" id="pc-btn-sync"><i class="fa fa-refresh"></i> Sync Proxy-Cheap Account</button>
      <button class="btn btn-default" id="pc-btn-whitelist"><i class="fa fa-shield"></i> Whitelist Router WAN IP</button>
      <button class="btn btn-default" id="pc-btn-health"><i class="fa fa-heartbeat"></i> Check Proxy Health</button>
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
    <h4>Upstream Proxies</h4>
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
    {% endif %}

    {% if curSection == 'routing' %}
    <h4>Source Rules (Interface / CIDR / OPNsense Alias)</h4>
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

    <hr/>
    <h4>Routing Profiles (Destination Split Routing)</h4>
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

    <hr/>
    <h4>Custom &amp; Subscribed Routing Lists</h4>
    <div class="pc-toolbar">
      <button class="btn btn-xs btn-default" id="pc-btn-sync-lists"><i class="fa fa-refresh"></i> Sync All Lists</button>
      <button class="btn btn-xs btn-info" id="pc-btn-browse-presets"><i class="fa fa-list"></i> Browse Preset Lists</button>
    </div>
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
    {{ partial("layout_partials/base_form", ['fields': generalForm, 'id': 'frm_general']) }}
    <div class="col-md-12" style="margin-top: 12px;">
      <button class="btn btn-primary" id="pc-btn-save-general"><i class="fa fa-save"></i> Save Settings</button>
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

  function loadOverview() {
    if (!$('#pc-card-daemon').length) return;
    ajaxGet('/api/proxycheap/service/stats', {}, function (data) {
      if (!data) return;
      $('#pc-card-daemon').html(data.xray_running
        ? '<span class="pc-badge pc-badge-ok">Running</span>'
        : '<span class="pc-badge pc-badge-err">Stopped</span>');
      const bal = data.account && data.account.balance != null ? ('$' + Number(data.account.balance).toFixed(2)) : '-';
      $('#pc-card-balance').text(bal);
      $('#pc-card-proxies').text((data.proxy_healthy || 0) + ' / ' + (data.proxy_total || 0));
    });
  }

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
    ajaxCall('/api/proxycheap/general/sync_self_service_vpn', {}, function (d) {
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
    mapDataToFormUI({'frm_general': '/api/proxycheap/general/get'}).done(function () {
      formatTokenizersUI();
      $('.selectpicker').selectpicker('refresh');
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
      saveFormToEndpoint('/api/proxycheap/general/set', 'frm_general', function () {
        setMsg('Settings saved.');
      });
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
            return '<button type="button" class="btn btn-xs btn-default pc-act-default" data-row-id="' + row.uuid + '" title="Set as Default"><span class="fa fa-star"></span></button> '
              + '<button type="button" class="btn btn-xs btn-default pc-act-test" data-row-id="' + row.uuid + '" title="Test Probe"><span class="fa fa-heartbeat"></span></button> '
              + '<button type="button" class="btn btn-xs btn-default pc-act-proto" data-row-id="' + row.uuid + '" data-proto="' + nextProto + '" title="Switch to ' + nextProto + '"><span class="fa fa-exchange"></span></button> '
              + '<button type="button" class="btn btn-xs btn-default pc-act-wl" data-row-id="' + row.uuid + '" title="Whitelist Router WAN IP"><span class="fa fa-shield"></span></button> '
              + '<button type="button" class="btn btn-xs btn-default pc-act-rotate" data-row-id="' + row.uuid + '" title="Rotate IP (Mobile)"><span class="fa fa-random"></span></button> '
              + '<button type="button" class="btn btn-xs btn-default command-edit" data-row-id="' + row.uuid + '"><span class="fa fa-pencil"></span></button> '
              + '<button type="button" class="btn btn-xs btn-default command-delete" data-row-id="' + row.uuid + '"><span class="fa fa-trash-o"></span></button>';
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
      const $l = $('<input type="text" class="form-control pc-r-list" placeholder="ai/openai or manual" style="width:32%;" />').val(r.list || '');
      const $e = $('<input type="text" class="form-control pc-r-entries" placeholder="example.com, 1.2.3.4" style="width:24%;" />').val(Array.isArray(r.entries) ? r.entries.join(', ') : '');
      const $a = $('<select class="form-control pc-r-action" style="width:18%;"><option value="proxy">Proxy</option><option value="direct">Direct</option><option value="block">Block</option></select>').val(r.action || 'proxy');
      const $p = $('<select class="form-control pc-r-proxy" style="width:20%;"></select>');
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
