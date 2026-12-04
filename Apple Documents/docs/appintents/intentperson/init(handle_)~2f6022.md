---
title: "init(handle:)"
path: /documentation/appintents/intentperson/init(handle:)
url: https://developer.apple.com/documentation/appintents/intentperson/init(handle:)
kind: init
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(handle:)

*Initializer*

Initializes an `IntentPerson` from a raw handle, like a phone number or an email address. Use this initializer when the value is not linked to a known contact.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
init(handle: IntentPerson.Handle)
```

## See Also

### Creating a handle

- [`init(emailAddress:label:)`](handle-swift.struct/init(emailaddress_label_)~274bdb.md)
- [`init(phoneNumber:label:)`](handle-swift.struct/init(phonenumber_label_)~352da6.md)
- [`init(identifier:name:handle:aliases:isMe:image:)`](init(identifier_name_handle_aliases_isme_image_)~2fc975.md)
- [`init(_:label:)`](handle-swift.struct/init(__label_)~7b1c61.md)
- [`init(applicationDefined:label:)`](handle-swift.struct/init(applicationdefined_label_)~7805b7.md)
