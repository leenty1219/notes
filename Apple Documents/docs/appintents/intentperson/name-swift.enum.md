---
title: "IntentPerson.Name"
path: /documentation/appintents/intentperson/name-swift.enum
url: https://developer.apple.com/documentation/appintents/intentperson/name-swift.enum
kind: enum
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentPerson.Name

*Enumeration*

A type that stores name-related information for a person.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
enum Name
```

## Topics

### Getting a displayable name

- [`IntentPerson.Name.displayName(_:)`](name-swift.enum/displayname(__)~aefc0d.md) — The user-visible display name of this `IntentPerson`.

### Getting the name components

- [`IntentPerson.Name.components(_:)`](name-swift.enum/components(__)~7d54b2.md) — Structured components of this `IntentPerson`’s name

### Enumeration Cases

- [`IntentPerson.Name.unknown`](name-swift.enum/unknown.md) — Unknown name, as in the case where the `IntentPerson` simply wraps a `Handle`.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the person’s name

- [`name`](name-swift.property.md) — The name of this `IntentPerson`
