---
title: "IntentPerson.Handle.Value"
path: /documentation/appintents/intentperson/handle-swift.struct/value-swift.enum
url: https://developer.apple.com/documentation/appintents/intentperson/handle-swift.struct/value-swift.enum
kind: enum
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentPerson.Handle.Value

*Enumeration*

A type that describes the type of contact information in the handle, such as whether it is an email address, or a phone number.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
enum Value
```

## Topics

### Enumeration Cases

- [`IntentPerson.Handle.Value.applicationDefined(_:)`](value-swift.enum/applicationdefined(__)~ed6f53.md) — An application-defined point of contact, such as a username of an a social networking service
- [`IntentPerson.Handle.Value.emailAddress(_:)`](value-swift.enum/emailaddress(__)~484993.md)
- [`IntentPerson.Handle.Value.phoneNumber(_:)`](value-swift.enum/phonenumber(__)~2d6064.md)

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the handle’s value

- [`value`](value-swift.property.md) — The string value for this `Handle`, such as the specific phone number or email address
