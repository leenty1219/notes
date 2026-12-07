---
title: "UUID"
path: /documentation/foundation/uuid
url: https://developer.apple.com/documentation/foundation/uuid
kind: struct
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 6.0+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# UUID

*Structure*

A universally unique value to identify types, interfaces, and other items.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 6.0+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct UUID
```

## Topics

### Creating UUIDs

- [`init()`](uuid/init().md) — Creates a UUID with RFC 4122 version 4 random bytes.
- [`init(uuid:)`](uuid/init(uuid_)~4d8bf2.md) — Creates a UUID from the uuid C-language structure.
- [`init(uuidString:)`](uuid/init(uuidstring_)~4435f2.md) — Creates a UUID from a string representation.

### Getting UUID Values

- [`uuid`](uuid/uuid.md) — Returns the UUID as bytes.
- [`uuidString`](uuid/uuidstring.md) — Returns a string created from the UUID, such as “E621E1F8-C36C-495A-93FC-0C247A3E6E5F”

### Using Reference Types

- [`NSUUID`](nsuuid.md) — A universally unique value that can be used to identify types, interfaces, and other items.

### Type Methods

- [`random(using:)`](uuid/random(using_)~ebedc3.md) — Generates a new random UUID.

## Relationships

### Conforms To

- [`CVAttachmentValueRepresentable`](../corevideo/cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`Comparable`](../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`EntityIdentifierConvertible`](../appintents/entityidentifierconvertible.md) — An interface for converting between an entity’s identifier and its string representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`ReferenceConvertible`](referenceconvertible.md) — A decoration applied to types that are backed by a Foundation reference type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
