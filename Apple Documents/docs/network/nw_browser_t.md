---
title: "nw_browser_t"
path: /documentation/network/nw_browser_t
url: https://developer.apple.com/documentation/network/nw_browser_t
kind: typealias
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+"
---

# nw_browser_t

*Type Alias*

An object you use to browse for available network services.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias nw_browser_t = any OS_nw_browser
```

## Topics

### Essentials

- [`NSBonjourServices`](../bundleresources/information-property-list/nsbonjourservices.md) — Bonjour service types browsed by the app.
- [`NSLocalNetworkUsageDescription`](../bundleresources/information-property-list/nslocalnetworkusagedescription.md) — A message that tells people why the app is requesting access to the local network.

### Browsing for Services

- [`nw_browser_create(_:_:)`](nw_browser_create(____)~3b197d.md) — Initializes a browser with a type of service to discover.
- [`nw_browse_descriptor_t`](nw_browse_descriptor_t.md) — A service description used to discover Bonjour services.
- [`nw_browser_set_queue(_:_:)`](nw_browser_set_queue(____)~b87df9.md) — Sets the queue on which all browser events will be delivered.
- [`nw_browser_start(_:)`](nw_browser_start(__)~28048c.md) — Starts browsing for services.
- [`nw_browser_set_browse_results_changed_handler(_:_:)`](nw_browser_set_browse_results_changed_handler(____)~8f0e60.md) — Sets the handler to receive updates about discovered services.
- [`nw_browser_browse_results_changed_handler_t`](nw_browser_browse_results_changed_handler_t.md) — A handler that delivers updates about discovered services.
- [`nw_browse_result_t`](nw_browse_result_t.md) — A discovered service and metadata about the service.

### Managing Browsers

- [`nw_browser_set_state_changed_handler(_:_:)`](nw_browser_set_state_changed_handler(____)~ee85cf.md) — Sets a handler to receive browser state updates.
- [`nw_browser_state_changed_handler_t`](nw_browser_state_changed_handler_t.md) — A handler that delivers browser state updates with associated errors.
- [`nw_browser_state_t`](nw_browser_state_t.md) — States indicating whether a browser is able to discover services.
- [`nw_browser_cancel(_:)`](nw_browser_cancel(__)~1d7261.md) — Stops browsing for services.

### Inspecting Browsers

- [`nw_browser_copy_browse_descriptor(_:)`](nw_browser_copy_browse_descriptor(__)~e8a484.md) — Accesses the service descriptor with which the browser was created.
- [`nw_browser_copy_parameters(_:)`](nw_browser_copy_parameters(__)~72d684.md) — Accesses the parameters with which the browser was created.
