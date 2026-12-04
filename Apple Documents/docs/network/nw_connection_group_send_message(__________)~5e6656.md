---
title: "nw_connection_group_send_message(_:_:_:_:_:)"
path: /documentation/network/nw_connection_group_send_message(_:_:_:_:_:)
url: https://developer.apple.com/documentation/network/nw_connection_group_send_message(_:_:_:_:_:)
kind: func
module: Network
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# nw_connection_group_send_message(_:_:_:_:_:)

*Function*

Sends data to the entire group, or to a specific member of the group.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
func nw_connection_group_send_message(_ group: nw_connection_group_t, _ content: dispatch_data_t?, _ endpoint: nw_endpoint_t?, _ context: nw_content_context_t, _ completion: @escaping nw_connection_group_send_completion_t)
```

## Parameters

- `group`: The connection group you use to send.
- `content`: The data to send.
- `endpoint`: An optional endpoint that specifies a member of the group that receives the data. If the endpoint is `nil`, the data will be sent to the entire group.
- `context`: The metadata that defines how the message is sent.
- `completion`: A completion that notifies you when the connection group has processed and sent the data.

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
