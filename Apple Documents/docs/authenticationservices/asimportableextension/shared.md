---
title: "ASImportableExtension.Shared"
path: /documentation/authenticationservices/asimportableextension/shared
url: https://developer.apple.com/documentation/authenticationservices/asimportableextension/shared
kind: struct
module: Authentication Services
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+"
---

# ASImportableExtension.Shared

*Structure*

The “Shared” extension that indicates how an Item or Collection is shared.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+

```swift
struct Shared
```

## Topics

### Structures

- [`ASImportableExtension.Shared.SharingAccessor`](shared/sharingaccessor.md)

### Initializers

- [`init(accessors:)`](shared/init(accessors_)~607cd5.md)

### Instance Properties

- [`accessors`](shared/accessors.md) — The accessors that have been granted access to this shared entity.

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
