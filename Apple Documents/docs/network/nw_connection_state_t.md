---
title: "nw_connection_state_t"
path: /documentation/network/nw_connection_state_t
url: https://developer.apple.com/documentation/network/nw_connection_state_t
kind: struct
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+"
---

# nw_connection_state_t

*Structure*

States indicating whether a connection can be used to send and receive data.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct nw_connection_state_t
```

## Topics

### Connection States

- [`nw_connection_state_invalid`](nw_connection_state_invalid.md) — The connection is not valid.
- [`nw_connection_state_waiting`](nw_connection_state_waiting.md) — The connection is waiting for a network path change.
- [`nw_connection_state_preparing`](nw_connection_state_preparing.md) — The connection in the process of being established.
- [`nw_connection_state_ready`](nw_connection_state_ready.md) — The connection is established, and ready to send and receive data.
- [`nw_connection_state_failed`](nw_connection_state_failed.md) — The connection has disconnected or encountered an error.
- [`nw_connection_state_cancelled`](nw_connection_state_cancelled.md) — The connection has been canceled.

### Initializers

- [`init(_:)`](nw_connection_state_t/init(__)~00a2b9.md)
- [`init(rawValue:)`](nw_connection_state_t/init(rawvalue_)~856649.md)

### Instance Properties

- [`rawValue`](nw_connection_state_t/rawvalue.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### C Network Structures

- [`nw_connection_group_state_t`](nw_connection_group_state_t.md) — States that indicate whether you can use a connection group to send and receive messages.
- [`nw_browser_state_t`](nw_browser_state_t.md) — States indicating whether a browser is able to discover services.
- [`nw_data_transfer_report_state_t`](nw_data_transfer_report_state_t.md) — States indicating whether a data transfer report is collected yet.
- [`nw_endpoint_type_t`](nw_endpoint_type_t.md) — The type of a network endpoint, such as a host or a service.
- [`nw_error_domain_t`](nw_error_domain_t.md) — The error domain for errors used by the Network framework.
- [`nw_ethernet_channel_state_t`](nw_ethernet_channel_state_t.md) — States indicating whether an Ethernet channel is able to send and receive frames.
- [`nw_framer_start_result_t`](nw_framer_start_result_t.md) — Results that you send to indicate the disposition of your protocol after the start handler is invoked.
- [`nw_interface_type_t`](nw_interface_type_t.md) — Types of network interfaces, based on their link layer media types.
- [`nw_ip_ecn_flag_t`](nw_ip_ecn_flag_t.md) — Flag values for Explicit Congestion Notifications in IP packets.
- [`nw_ip_local_address_preference_t`](nw_ip_local_address_preference_t.md) — Types of local addresses that can be selected, such as temporary or stable.
- [`nw_ip_version_t`](nw_ip_version_t.md) — IP versions to require on connections and listeners.
- [`nw_listener_state_t`](nw_listener_state_t.md) — States indicating whether a listener is able to accept incoming connections.
- [`nw_multipath_service_t`](nw_multipath_service_t.md) — Modes in which a connection can support multipath protocols.
- [`nw_parameters_expired_dns_behavior_t`](nw_parameters_expired_dns_behavior_t.md) — Options for configuring how expired DNS answers should be used.
- [`nw_path_status_t`](nw_path_status_t.md) — Status values indicating whether a path can be used by connections.
