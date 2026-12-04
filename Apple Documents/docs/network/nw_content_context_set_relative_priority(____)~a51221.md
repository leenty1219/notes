---
title: "nw_content_context_set_relative_priority(_:_:)"
path: /documentation/network/nw_content_context_set_relative_priority(_:_:)
url: https://developer.apple.com/documentation/network/nw_content_context_set_relative_priority(_:_:)
kind: func
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# nw_content_context_set_relative_priority(_:_:)

*Function*

Sets the relative value of priority used to reorder contexts when sending.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
func nw_content_context_set_relative_priority(_ context: nw_content_context_t, _ relative_priority: Double)
```

## Discussion

Relative priority of contexts only affects ordering when there is a queue of messages to be sent. The priority is a double ranging from 0.0 to 1.0, where default messages are set to 0.5.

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
