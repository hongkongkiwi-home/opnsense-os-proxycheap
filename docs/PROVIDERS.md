# Proxy providers

The plugin ships with one provider, Proxy-Cheap, behind a registry so other
upstream proxy vendors can be added without touching routing, rendering, health
checks, or lists.

## Where the boundary sits

Everything provider-specific lives in `daemon/src/providers.rs` plus the HTTP
client it wraps (`daemon/src/proxycheap_api.rs`). Everything above the boundary
works on the provider-neutral proxy object that the daemon writes into
`/var/db/proxycheap_sync_payload.json`:

```
general.provider  ->  providers::build()  ->  Box<dyn ProxyProvider>
                                                    |
                            list/whitelist/rotate/protocol/auth-type/auto-extend
                                                    |
                                    neutral Proxy objects -> sync_proxies.php
```

PHP never talks to a vendor API. `GeneralController::providersAction()` returns
the registry from `proxycheap-daemon providers`, and the UI uses the capability
flags from that response to show or hide actions.

## Registry entry

Each provider publishes a `Descriptor`:

| field | purpose |
| --- | --- |
| `id` | stable config value, stored in `general.provider` |
| `display_name` | label in the UI and in the toolbar badge |
| `default_api_base` | used when `general.api_base_url` is empty |
| `docs_url` | vendor API docs |
| `credentials_help` | one-line credential hint shown on the settings page |
| `capabilities` | which operations the provider implements |

Unknown ids are rejected at build time with the list of registered providers, so
a typo or a removed provider fails loudly instead of silently routing through
Proxy-Cheap.

## Adding a provider

1. Implement `ProxyProvider` for the new vendor. Only `descriptor()`,
   `auth_method()`, and the operations you support need bodies; unsupported ones
   keep the trait default and return
   `provider '<id>' does not support <operation>`.
2. Add a `Descriptor` to `REGISTRY` in `daemon/src/providers.rs` and a match arm
   in `providers::build()`.
3. Add an `OptionValue` for the id under `provider` in
   `src/opnsense/mvc/app/models/OPNsense/ProxyCheap/General.xml`, so the settings
   dropdown and config validation accept it.
4. Map the vendor's proxy JSON onto the neutral proxy object. `Proxy-Cheap` uses
   serde field mapping in `proxycheap_api.rs`; other providers can build the same
   struct directly. Keep `id`, connection host/port(s), credentials or
   whitelisted IPs, country, network type, protocol, and bandwidth fields filled
   in, because PF/Xray rendering and `ProxyResolver::mapApiProxy()` read exactly
   those.
5. If the vendor needs different credentials, either reuse the generic
   `api_key` / `api_secret` / `session_token` fields or add provider fields and
   read them in that provider's constructor.

## Capability flags

The flags are intentionally coarse, one per user-facing action:

`api_key_auth`, `session_token_auth`, `balance`, `proxy_list`, `whitelist_ip`,
`rotate_ip`, `change_protocol`, `change_auth_type`, `auto_extend`.

The UI disables or hides an action whose flag is `false`; the daemon still
rejects the call, so a stale browser tab cannot bypass the capability check.

## Compatibility notes

- `api_base_url` defaults to the provider's `default_api_base` when left empty.
- `UpstreamProxy.proxycheap_id` stores the upstream provider's proxy id for any
  provider. The name is historical; it is not vendor-specific in behaviour.
- `source` on a synced proxy row records the provider id, so switching providers
  will not adopt the previous provider's rows as its own.
- Synced rows are disabled rather than deleted when they disappear upstream,
  matching the existing Proxy-Cheap behaviour.
