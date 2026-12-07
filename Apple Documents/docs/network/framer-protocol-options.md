---
title: "Framer Protocol Options"
path: /documentation/network/framer-protocol-options
url: https://developer.apple.com/documentation/network/framer-protocol-options
kind: collectionGroup
module: Network
---

# Framer Protocol Options

*API Collection*

Create custom protocols to frame applications messages over a connection.

## Topics

### Adding Framers to Connections

- [`nw_framer_create_definition(_:_:_:)`](nw_framer_create_definition(______)~2831db.md) — Initializes a new protocol definition based on your protocol implementation.
- [`nw_framer_start_handler_t`](nw_framer_start_handler_t.md) — A handler that represents the entry point into your custom protocol.
- [`nw_framer_t`](nw_framer_t.md) — An object that represents a single instance of your custom protocol running in a connection.
- [`nw_framer_start_result_t`](nw_framer_start_result_t.md) — Results that you send to indicate the disposition of your protocol after the start handler is invoked.
- [`NW_FRAMER_CREATE_FLAGS_DEFAULT`](nw_framer_create_flags_default.md) — A constant flag value that indicates that the default framer protocol behavior should be used.
- [`nw_framer_create_options(_:)`](nw_framer_create_options(__)~34e0c3.md) — Initializes a set of protocol options with a custom framer definition.

### Handling Output Data

- [`nw_framer_set_output_handler(_:_:)`](nw_framer_set_output_handler(____)~c078f8.md) — Sets a block to handle new outbound messages.
- [`nw_framer_output_handler_t`](nw_framer_output_handler_t.md) — A handler that notifies your protocol about a new outbound message.
- [`nw_framer_parse_output(_:_:_:_:_:)`](nw_framer_parse_output(__________)~569a98.md) — Examines the content of output data while inside your output handler.
- [`nw_framer_parse_completion_t`](nw_framer_parse_completion_t.md) — A handler that examines a range of data being sent or received.
- [`nw_framer_write_output(_:_:_:)`](nw_framer_write_output(______)~5966c0.md) — Sends arbitrary output data in a buffer from your protocol to the next protocol.
- [`nw_framer_write_output_data(_:_:)`](nw_framer_write_output_data(____)~6f7f50.md) — Sends arbitrary output data from your protocol to the next protocol.
- [`nw_framer_write_output_no_copy(_:_:)`](nw_framer_write_output_no_copy(____)~2769a8.md) — Sends a specific number of bytes from a message while inside your output handler.
- [`nw_framer_pass_through_output(_:)`](nw_framer_pass_through_output(__)~618439.md) — Indicates that your protocol no longer needs to handle output data.

### Handling Input Data

- [`nw_framer_set_input_handler(_:_:)`](nw_framer_set_input_handler(____)~a0fa4f.md) — Sets a block to handle new inbound data.
- [`nw_framer_input_handler_t`](nw_framer_input_handler_t.md) — A handler that notifies your protocol that new inbound data is available to parse.
- [`nw_framer_parse_input(_:_:_:_:_:)`](nw_framer_parse_input(__________)~3e13f3.md) — Examines the content of input data while inside your input handler block.
- [`nw_framer_parse_completion_t`](nw_framer_parse_completion_t.md) — A handler that examines a range of data being sent or received.
- [`nw_framer_deliver_input(_:_:_:_:_:)`](nw_framer_deliver_input(__________)~fc7489.md) — Delivers an inbound message containing arbitrary data from your protocol to the application.
- [`nw_framer_deliver_input_no_copy(_:_:_:_:)`](nw_framer_deliver_input_no_copy(________)~cdf26b.md) — Delivers an inbound message containing a specific number of next received bytes.
- [`nw_framer_pass_through_input(_:)`](nw_framer_pass_through_input(__)~27ce49.md) — Indicates that your protocol no longer needs to handle input data.

### Customizing Framer Messages

- [`nw_framer_message_t`](nw_framer_message_t.md) — A message for a custom protocol, in which you can store arbitrary key-value pairs.
- [`nw_protocol_metadata_is_framer_message(_:)`](nw_protocol_metadata_is_framer_message(__)~108ada.md) — Checks if a metadata object represents a custom framer protocol message.
- [`nw_framer_protocol_create_message(_:)`](nw_framer_protocol_create_message(__)~7e5269.md) — Initializes an empty message for a custom framer definition.
- [`nw_framer_message_create(_:)`](nw_framer_message_create(__)~623634.md) — Initializes an empty message from within a framer implementation.
- [`nw_framer_message_set_value(_:_:_:_:)`](nw_framer_message_set_value(________)~42f672.md) — Sets a value to be stored in a framer message, with a completion to call to disposed the stored value when the message is released.
- [`nw_framer_message_dispose_value_t`](nw_framer_message_dispose_value_t.md) — A handler that’s invoked when your custom value needs to be released due to a message being released or the value being replaced.
- [`nw_framer_message_set_object_value(_:_:_:)`](nw_framer_message_set_object_value(______)~fc3495.md) — Sets an NSObject value to be stored in a framer message.
- [`nw_framer_message_access_value(_:_:_:)`](nw_framer_message_access_value(______)~fc1653.md) — Accesses a custom value stored in a framer message.
- [`nw_framer_message_copy_object_value(_:_:)`](nw_framer_message_copy_object_value(____)~e1cf78.md) — Accesses an NSObject value stored in a framer message.

### Managing Instance Lifetime

- [`nw_framer_mark_ready(_:)`](nw_framer_mark_ready(__)~b8f80f.md) — Indicates to a connection that your protocol’s handshake is complete.
- [`nw_framer_mark_failed_with_error(_:_:)`](nw_framer_mark_failed_with_error(____)~09df3f.md) — Indicates to a connection that your protocol has encountered an error, or has gracefully closed.
- [`nw_framer_prepend_application_protocol(_:_:)`](nw_framer_prepend_application_protocol(____)~14cc84.md) — Dynamically adds another protocol that will run above your protocol after your protocol calls [`nw_framer_mark_ready(_:)`](nw_framer_mark_ready(__)~b8f80f.md).
- [`nw_framer_set_stop_handler(_:_:)`](nw_framer_set_stop_handler(____)~42e0b8.md) — Sets a block to handle when the connection is being closed.
- [`nw_framer_stop_handler_t`](nw_framer_stop_handler_t.md) — A handler that requests that your protocol send any final messages to close the connection.
- [`nw_framer_set_cleanup_handler(_:_:)`](nw_framer_set_cleanup_handler(____)~775d8f.md) — Sets a block to handle the final cleanup of allocations made by your protocol instance.
- [`nw_framer_cleanup_handler_t`](nw_framer_cleanup_handler_t.md) — A handler that tells your protocol to clean up all allocations before being deallocated.

### Inspecting Instance Properties

- [`nw_framer_copy_remote_endpoint(_:)`](nw_framer_copy_remote_endpoint(__)~8bed77.md) — Accesses the remote endpoint of the connection in which your protocol is running.
- [`nw_framer_copy_local_endpoint(_:)`](nw_framer_copy_local_endpoint(__)~52d35b.md) — Accesses the local endpoint of the connection in which your protocol is running.
- [`nw_framer_copy_parameters(_:)`](nw_framer_copy_parameters(__)~78f14c.md) — Accesses the parameters of the connection in which your protocol is running.

### Handling Asynchronous Events

- [`nw_framer_schedule_wakeup(_:_:)`](nw_framer_schedule_wakeup(____)~2e4d6e.md) — Requests that the [`nw_framer_wakeup_handler_t`](nw_framer_wakeup_handler_t.md) be called on your protocol at a specific time in the future.
- [`NW_FRAMER_WAKEUP_TIME_FOREVER`](nw_framer_wakeup_time_forever.md) — A sentinel value that indicates that no wakeup should be delivered.
- [`nw_framer_set_wakeup_handler(_:_:)`](nw_framer_set_wakeup_handler(____)~c0b07a.md) — Sets a handler to receive scheduled wakeup events.
- [`nw_framer_wakeup_handler_t`](nw_framer_wakeup_handler_t.md) — A handler that delivers a scheduled wakeup event.
- [`nw_framer_async(_:_:)`](nw_framer_async(____)~cd9f16.md) — Requests that a block be executed on the connection’s internal scheduling context.
- [`nw_framer_block_t`](nw_framer_block_t.md) — A block to be invoked asynchronously on your framer protocol’s scheduling context.

## See Also

### Network Protocols

- [TCP Options](tcp-options.md) — Configure options for connections that use the Transmission Control Protocol.
- [TLS Options](tls-options.md) — Configure options for connections that use Transport Layer Security.
- [QUIC Options](quic-options.md) — Configure options for connections that use the QUIC transport protocol.
- [UDP Options](udp-options.md) — Configure options for connections that use the User Datagram Protocol.
- [IP Options](ip-options.md) — Configure Internet Protocol options on connections.
- [WebSocket Options](websocket-options.md) — Configure options for connections that use WebSocket.
