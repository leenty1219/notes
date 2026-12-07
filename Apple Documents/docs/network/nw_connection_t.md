---
title: "nw_connection_t"
path: /documentation/network/nw_connection_t
url: https://developer.apple.com/documentation/network/nw_connection_t
kind: typealias
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+"
---

# nw_connection_t

*Type Alias*

A bidirectional data connection between a local endpoint and a remote endpoint.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias nw_connection_t = any OS_nw_connection
```

## Topics

### Creating Connections

- [`nw_connection_create(_:_:)`](nw_connection_create(____)~437d68.md) — Initializes a new connection to a remote endpoint.
- [`nw_connection_set_queue(_:_:)`](nw_connection_set_queue(____)~58bf38.md) — Sets the queue on which all connection events are delivered.
- [`nw_connection_start(_:)`](nw_connection_start(__)~54b9e8.md) — Starts establishing a connection.
- [`nw_connection_restart(_:)`](nw_connection_restart(__)~b80a7e.md) — Restarts a connection that is in the waiting state.

### Handling State Updates

- [`nw_connection_state_t`](nw_connection_state_t.md) — States indicating whether a connection can be used to send and receive data.
- [`nw_connection_set_state_changed_handler(_:_:)`](nw_connection_set_state_changed_handler(____)~4acb55.md) — Sets a handler to receive connection state updates.
- [`nw_connection_state_changed_handler_t`](nw_connection_state_changed_handler_t.md) — A handler that delivers connection state updates with associated errors.

### Sending and Receiving Data

- [`nw_connection_send(_:_:_:_:_:)`](nw_connection_send(__________)~9904c3.md) — Sends data on a connection.
- [`nw_connection_send_completion_t`](nw_connection_send_completion_t.md) — A completion handler that indicates when the connection has finished processing sent content.
- [`nw_content_context_t`](nw_content_context_t.md) — A representation of a message to send or receive, containing protocol metadata and send properties.
- [`nw_connection_receive(_:_:_:_:)`](nw_connection_receive(________)~25e299.md) — Schedules a single receive completion handler, with a range indicating how many bytes the handler can receive at one time.
- [`nw_connection_receive_completion_t`](nw_connection_receive_completion_t.md) — A completion handler that indicates when content has been received by the connection, or that an error was encountered.
- [`nw_connection_receive_message(_:_:)`](nw_connection_receive_message(____)~451660.md) — Schedules a single receive completion handler for a complete message, as opposed to a range of bytes.
- [`nw_connection_batch(_:_:)`](nw_connection_batch(____)~f0e4f0.md) — Defines a block in which calls to send and receive are processed as a batch to improve performance.
- [`nw_connection_get_maximum_datagram_size(_:)`](nw_connection_get_maximum_datagram_size(__)~43348e.md) — Accesses the maximum size of a datagram message that can be sent on a connection.

### Canceling Connections

- [`nw_connection_cancel(_:)`](nw_connection_cancel(__)~9a965b.md) — Cancels the connection and gracefully disconnects any established network protocols.
- [`nw_connection_force_cancel(_:)`](nw_connection_force_cancel(__)~5055a8.md) — Cancels the connection and immediately disconnects any established network protocols.
- [`nw_connection_cancel_current_endpoint(_:)`](nw_connection_cancel_current_endpoint(__)~a1fe69.md) — Causes the current endpoint to be rejected, allowing the connection to try another resolved address.

### Handling Path Updates

- [`nw_connection_copy_current_path(_:)`](nw_connection_copy_current_path(__)~bf9d43.md) — Accesses the network path the connection is using.
- [`nw_connection_set_path_changed_handler(_:_:)`](nw_connection_set_path_changed_handler(____)~6ef5d7.md) — Sets a handler that receives network path updates.
- [`nw_connection_path_event_handler_t`](nw_connection_path_event_handler_t.md) — A handler that delivers network path updates.
- [`nw_connection_set_viability_changed_handler(_:_:)`](nw_connection_set_viability_changed_handler(____)~210893.md) — Sets a handler that receives updates when data can be sent and received.
- [`nw_connection_set_better_path_available_handler(_:_:)`](nw_connection_set_better_path_available_handler(____)~837b9a.md) — Sets a handler that receives updates when an alternative network path is preferred over the current path.
- [`nw_connection_boolean_event_handler_t`](nw_connection_boolean_event_handler_t.md) — A handler that receives Boolean state updates from a connection, such as viability and better path state.

### Collecting Connection Metrics

- [`nw_establishment_report_t`](nw_establishment_report_t.md) — A report that provides metrics about how a connection was established.
- [`nw_connection_access_establishment_report(_:_:_:)`](nw_connection_access_establishment_report(______)~5325d9.md) — Requests a copy of the connection’s establishment report once the connection is in the ready state.
- [`nw_establishment_report_access_block_t`](nw_establishment_report_access_block_t.md) — A block that delivers a connection’s establishment report when it’s in the ready state.
- [`nw_data_transfer_report_t`](nw_data_transfer_report_t.md) — A report that provides metrics about data being sent and received on a connection.
- [`nw_connection_create_new_data_transfer_report(_:)`](nw_connection_create_new_data_transfer_report(__)~558b7f.md) — Begins a new data transfer report, which can later be collected.

### Copying Connection State

- [`nw_connection_copy_protocol_metadata(_:_:)`](nw_connection_copy_protocol_metadata(____)~b6cd53.md) — Retrieves the connection-wide metadata for a specific protocol.
- [`nw_connection_copy_endpoint(_:)`](nw_connection_copy_endpoint(__)~6c92dc.md) — Accesses the endpoint with which the connection was created.
- [`nw_connection_copy_parameters(_:)`](nw_connection_copy_parameters(__)~c7f760.md) — Accesses the parameters with which the connection was created.
- [`nw_connection_copy_description(_:)`](nw_connection_copy_description(__)~2ca1eb.md) — Copies the description of the connection as a string.
