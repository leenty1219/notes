---
title: "CKDatabase.Scope"
path: /documentation/cloudkit/ckdatabase/scope
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/scope
kind: enum
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# CKDatabase.Scope

*Enumeration*

Constants that represent the scope of a database.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
enum Scope
```

## Topics

### Database Scopes

- [`CKDatabase.Scope.public`](scope/public.md) — The public database.
- [`CKDatabase.Scope.private`](scope/private.md) — The private database.
- [`CKDatabase.Scope.shared`](scope/shared.md) — The shared database.

### Initializers

- [`init(rawValue:)`](scope/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the Database Type

- [`databaseScope`](databasescope.md) — The type of database.
