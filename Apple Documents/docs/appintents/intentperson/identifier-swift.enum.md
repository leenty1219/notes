---
title: "IntentPerson.Identifier"
path: /documentation/appintents/intentperson/identifier-swift.enum
url: https://developer.apple.com/documentation/appintents/intentperson/identifier-swift.enum
kind: enum
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentPerson.Identifier

*Enumeration*

A type that manages a unique identifier for a person.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
enum Identifier
```

## Topics

### Getting the identifier types

- [`IntentPerson.Identifier.contact(_:)`](identifier-swift.enum/contact(__)~b0575f.md) — An identifier from the Contacts framework (see `CNContact.identifier`)
- [`IntentPerson.Identifier.applicationDefined(_:)`](identifier-swift.enum/applicationdefined(__)~ed6f53.md) — An identifier specific to your app

### Enumeration Cases

- [`IntentPerson.Identifier.unknown`](identifier-swift.enum/unknown.md) — Unknown identifier, as in the case where the `IntentPerson` simply wraps a `Handle`.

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

### Getting person-related identifiers

- [`identifier`](identifier-swift.property.md)
