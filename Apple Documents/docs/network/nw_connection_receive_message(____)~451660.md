---
title: "nw_connection_receive_message(_:_:)"
path: /documentation/network/nw_connection_receive_message(_:_:)
url: https://developer.apple.com/documentation/network/nw_connection_receive_message(_:_:)
kind: func
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# nw_connection_receive_message(_:_:)

*Function*

Schedules a single receive completion handler for a complete message, as opposed to a range of bytes.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
func nw_connection_receive_message(_ connection: nw_connection_t, _ completion: @escaping nw_connection_receive_completion_t)
```

## Parameters

- `connection`: A network connection instance.
- `completion`: A receive completion is invoked exactly once for a call to receive. The completion indicates that the requested content has been received (in which case the content is delivered), or else an error has occurred.

  The completion delivers the received content, which may be nil if the message is complete or an error occurred, the message context, a flag indicating if the message is complete, and any associated error.

## Discussion

Receiving messages allows you to deal with complete datagrams or application-layer messages without needing to reconstruct a stream.

If you are using UDP, receiving a message will deliver a single datagram.

If you request to receive a message on a protocol that is otherwise an unbounded bytestream, like TCP or TLS, note that this will not deliver any data until the stream is closed by the peer.

In order to use messages on top of a bytestream protocol, add [WebSocket Options](websocket-options.md) or custom [Framer Protocol Options](framer-protocol-options.md) to your protocol stack.

## See Also

### Functions

- [`nw_advertise_descriptor_copy_txt_record_object(_:)`](nw_advertise_descriptor_copy_txt_record_object(__)~cceda2.md) — Accesses the TXT record to advertise with the service.
- [`nw_advertise_descriptor_create_application_service(_:)`](nw_advertise_descriptor_create_application_service(__)~105875.md)
- [`nw_advertise_descriptor_create_bonjour_service(_:_:_:)`](nw_advertise_descriptor_create_bonjour_service(______)~89b8c3.md) — Initializes a Bonjour service to advertise.
- [`nw_advertise_descriptor_get_application_service_name(_:)`](nw_advertise_descriptor_get_application_service_name(__)~39f8a1.md)
- [`nw_advertise_descriptor_get_no_auto_rename(_:)`](nw_advertise_descriptor_get_no_auto_rename(__)~5ef60d.md) — Checks whether the service prohibits automatic renaming in the event of a name conflict.
- [`nw_advertise_descriptor_set_no_auto_rename(_:_:)`](nw_advertise_descriptor_set_no_auto_rename(____)~182792.md) — Sets a Boolean to indicate whether the service prohibits automatic renaming in the event of a name conflict.
- [`nw_advertise_descriptor_set_txt_record(_:_:_:)`](nw_advertise_descriptor_set_txt_record(______)~baf5cd.md) — Sets the TXT record as a raw buffer to advertise with the service.
- [`nw_advertise_descriptor_set_txt_record_object(_:_:)`](nw_advertise_descriptor_set_txt_record_object(____)~d7542c.md) — Sets the TXT record to advertise with the service.
- [`nw_browse_descriptor_create_application_service(_:)`](nw_browse_descriptor_create_application_service(__)~465f55.md)
- [`nw_browse_descriptor_create_bonjour_service(_:_:)`](nw_browse_descriptor_create_bonjour_service(____)~55623d.md) — Initializes a service descriptor used to discover a Bonjour service.
- [`nw_browse_descriptor_get_application_service_name(_:)`](nw_browse_descriptor_get_application_service_name(__)~b80343.md)
- [`nw_browse_descriptor_get_bonjour_service_domain(_:)`](nw_browse_descriptor_get_bonjour_service_domain(__)~e40822.md) — Accesses the Bonjour service domain set on a browse descriptor.
- [`nw_browse_descriptor_get_bonjour_service_type(_:)`](nw_browse_descriptor_get_bonjour_service_type(__)~6d280b.md) — Accesses the Bonjour service type set on a browse descriptor.
- [`nw_browse_descriptor_get_include_txt_record(_:)`](nw_browse_descriptor_get_include_txt_record(__)~8bb954.md) — Checks if the browse descriptor requires including associated TXT records with all results.
- [`nw_browse_descriptor_set_include_txt_record(_:_:)`](nw_browse_descriptor_set_include_txt_record(____)~d51ccb.md) — Requires including associated TXT records with all results generated for this service descriptor.
