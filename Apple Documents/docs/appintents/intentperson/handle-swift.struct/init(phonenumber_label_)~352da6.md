---
title: "init(phoneNumber:label:)"
path: /documentation/appintents/intentperson/handle-swift.struct/init(phonenumber:label:)
url: https://developer.apple.com/documentation/appintents/intentperson/handle-swift.struct/init(phonenumber:label:)
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(phoneNumber:label:)

*Initializer*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init(phoneNumber phoneNumberString: String, label: IntentPerson.Handle.Label = .other)
```

## See Also

### Creating a handle

- [`init(emailAddress:label:)`](init(emailaddress_label_)~274bdb.md)
- [`init(identifier:name:handle:aliases:isMe:image:)`](../init(identifier_name_handle_aliases_isme_image_)~2fc975.md)
- [`init(handle:)`](../init(handle_)~2f6022.md) — Initializes an `IntentPerson` from a raw handle, like a phone number or an email address. Use this initializer when the value is not linked to a known contact.
- [`init(_:label:)`](init(__label_)~7b1c61.md)
- [`init(applicationDefined:label:)`](init(applicationdefined_label_)~7805b7.md)
