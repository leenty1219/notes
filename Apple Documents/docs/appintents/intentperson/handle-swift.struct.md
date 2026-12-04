---
title: "IntentPerson.Handle"
path: /documentation/appintents/intentperson/handle-swift.struct
url: https://developer.apple.com/documentation/appintents/intentperson/handle-swift.struct
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentPerson.Handle

*Structure*

A type that describes a single way to contact a person.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct Handle
```

## Topics

### Creating a handle

- [`init(emailAddress:label:)`](handle-swift.struct/init(emailaddress_label_)~274bdb.md)
- [`init(phoneNumber:label:)`](handle-swift.struct/init(phonenumber_label_)~352da6.md)
- [`init(identifier:name:handle:aliases:isMe:image:)`](init(identifier_name_handle_aliases_isme_image_)~2fc975.md)
- [`init(handle:)`](init(handle_)~2f6022.md) — Initializes an `IntentPerson` from a raw handle, like a phone number or an email address. Use this initializer when the value is not linked to a known contact.
- [`init(_:label:)`](handle-swift.struct/init(__label_)~7b1c61.md)
- [`init(applicationDefined:label:)`](handle-swift.struct/init(applicationdefined_label_)~7805b7.md)

### Getting the handle’s label

- [`label`](handle-swift.struct/label-swift.property.md)
- [`IntentPerson.Handle.Label`](handle-swift.struct/label-swift.enum.md) — A location description that applies to the handle’s content, for example a work or home phone number.

### Getting the handle’s value

- [`value`](handle-swift.struct/value-swift.property.md) — The string value for this `Handle`, such as the specific phone number or email address
- [`IntentPerson.Handle.Value`](handle-swift.struct/value-swift.enum.md) — A type that describes the type of contact information in the handle, such as whether it is an email address, or a phone number.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting identifying information

- [`handle`](handle-swift.property.md) — The primary `Handle` used to contact this `IntentPerson`
- [`aliases`](aliases.md) — Other secondary `Handle`s used to contact this `IntentPerson`, if any
- [`isMe`](isme.md) — Whether this `IntentPerson` represents the owner of the device
- [`image`](image.md) — An image representing this `IntentPerson`
- [`IntentPerson.ParameterMode`](parametermode.md) — The type of interface to show when someone chooses a parameter that contains information about a person.
