---
title: "nw_establishment_report_t"
path: /documentation/network/nw_establishment_report_t
url: https://developer.apple.com/documentation/network/nw_establishment_report_t
kind: typealias
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+"
---

# nw_establishment_report_t

*Type Alias*

A report that provides metrics about how a connection was established.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias nw_establishment_report_t = any OS_nw_establishment_report
```

## Topics

### Inspecting Connection Attempts

- [`nw_establishment_report_get_duration_milliseconds(_:)`](nw_establishment_report_get_duration_milliseconds(__)~1dda24.md) — Checks the total duration of the successful connection establishment attempt, from the preparing state to the ready state.
- [`nw_establishment_report_get_previous_attempt_count(_:)`](nw_establishment_report_get_previous_attempt_count(__)~e0e1b8.md) — Checks the number of attempts made before the successful attempt, when the connection moved from the preparing state back to the waiting state.
- [`nw_establishment_report_get_attempt_started_after_milliseconds(_:)`](nw_establishment_report_get_attempt_started_after_milliseconds(__)~19cf68.md) — Accesses the time between the call to start and the beginning of the successful connection attempt, in milliseconds.

### Inspecting Resolution

- [`nw_establishment_report_enumerate_resolution_reports(_:_:)`](nw_establishment_report_enumerate_resolution_reports(____)~f0a756.md)
- [`nw_report_resolution_report_enumerator_t`](nw_report_resolution_report_enumerator_t.md) — Iterates a list of resolution steps, as [`nw_resolution_report_t`](nw_resolution_report_t.md) objects, performed during connection establishment, in order from first resolved to last resolved.
- [`nw_resolution_report_t`](nw_resolution_report_t.md) — A description of a single DNS resolution step.
- [`nw_resolution_report_get_milliseconds(_:)`](nw_resolution_report_get_milliseconds(__)~5db0c5.md) — Accesses the duration of this resolution step, from when the query was issued to when the response was complete.
- [`nw_resolution_report_get_source(_:)`](nw_resolution_report_get_source(__)~fb3d94.md) — Accesses the source of the DNS response.
- [`nw_report_resolution_source_t`](nw_report_resolution_source_t.md) — Sources that may provide DNS responses.
- [`nw_resolution_report_get_protocol(_:)`](nw_resolution_report_get_protocol(__)~2d89a8.md) — Accesses the transport protocol your connection used for DNS resolution.
- [`nw_report_resolution_protocol_t`](nw_report_resolution_protocol_t.md) — A set of transport protocols connections use for DNS resolution.
- [`nw_resolution_report_copy_successful_endpoint(_:)`](nw_resolution_report_copy_successful_endpoint(__)~5a9f6d.md) — Accesses the resolved endpoint that led to the established connection.
- [`nw_resolution_report_copy_preferred_endpoint(_:)`](nw_resolution_report_copy_preferred_endpoint(__)~73f976.md) — Accesses the resolved endpoint that the connection used for its first connection attempt.
- [`nw_resolution_report_get_endpoint_count(_:)`](nw_resolution_report_get_endpoint_count(__)~ee8668.md) — Accesses the number of endpoints resolved in this step.
- [`nw_establishment_report_enumerate_resolutions(_:_:)`](nw_establishment_report_enumerate_resolutions(____)~0eb6d8.md) — Iterates a list of resolution steps performed during connection establishment, in order from first resolved to last resolved.
- [`nw_report_resolution_enumerator_t`](nw_report_resolution_enumerator_t.md) — A block used to enumerate resolution steps performed during connection establishment.

### Inspecting Protocol Handshakes

- [`nw_establishment_report_enumerate_protocols(_:_:)`](nw_establishment_report_enumerate_protocols(____)~5727b4.md) — Iterates a list of protocol handshakes in order from first completed to last completed.
- [`nw_report_protocol_enumerator_t`](nw_report_protocol_enumerator_t.md) — A block used to enumerate protocol handshakes performed during connection establishment.

### Checking for Proxies

- [`nw_establishment_report_get_proxy_configured(_:)`](nw_establishment_report_get_proxy_configured(__)~8449d6.md) — Checks whether a proxy was configured on the connection.
- [`nw_establishment_report_get_used_proxy(_:)`](nw_establishment_report_get_used_proxy(__)~c7930f.md) — Checks whether the connection used a proxy.
- [`nw_establishment_report_copy_proxy_endpoint(_:)`](nw_establishment_report_copy_proxy_endpoint(__)~d78620.md) — Accesses the endpoint of the proxy the connection used.

## See Also

### Data Types

- [`nw_advertise_descriptor_t`](nw_advertise_descriptor_t.md) — A description used to advertise the Bonjour service that a listener provides.
- [`nw_browse_descriptor_t`](nw_browse_descriptor_t.md) — A service description used to discover Bonjour services.
- [`nw_browse_result_change_t`](nw_browse_result_change_t.md) — Flags describing ways in which discovered services can change between specific results.
- [`nw_browse_result_enumerate_interface_t`](nw_browse_result_enumerate_interface_t.md) — A handler that enumerates the interfaces associated with a discovered service.
- [`nw_browse_result_t`](nw_browse_result_t.md) — A discovered service and metadata about the service.
- [`nw_browser_browse_results_changed_handler_t`](nw_browser_browse_results_changed_handler_t.md) — A handler that delivers updates about discovered services.
- [`nw_browser_state_changed_handler_t`](nw_browser_state_changed_handler_t.md) — A handler that delivers browser state updates with associated errors.
- [`nw_browser_t`](nw_browser_t.md) — An object you use to browse for available network services.
- [`nw_connection_boolean_event_handler_t`](nw_connection_boolean_event_handler_t.md) — A handler that receives Boolean state updates from a connection, such as viability and better path state.
- [`nw_connection_group_new_connection_handler_t`](nw_connection_group_new_connection_handler_t.md)
- [`nw_connection_group_receive_handler_t`](nw_connection_group_receive_handler_t.md) — A handler that receives inbound messages from members of the group.
- [`nw_connection_group_send_completion_t`](nw_connection_group_send_completion_t.md) — A completion to notify you when data has been processed and sent.
- [`nw_connection_group_state_changed_handler_t`](nw_connection_group_state_changed_handler_t.md) — A handler that receives connection group state updates.
- [`nw_connection_group_t`](nw_connection_group_t.md) — An object you use to communicate with a group of endpoints, such as an IP multicast group on a local network.
- [`nw_connection_path_event_handler_t`](nw_connection_path_event_handler_t.md) — A handler that delivers network path updates.
