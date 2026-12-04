---
title: "NSManagedObjectContextConcurrencyType"
path: /documentation/coredata/nsmanagedobjectcontextconcurrencytype
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontextconcurrencytype
kind: enum
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSManagedObjectContextConcurrencyType

*Enumeration*

The concurrency types you can use with a managed object context.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
enum NSManagedObjectContextConcurrencyType
```

## Topics

### Concurrency Types

- [`NSManagedObjectContextConcurrencyType.privateQueueConcurrencyType`](nsmanagedobjectcontextconcurrencytype/privatequeueconcurrencytype.md) — Specifies that the context will be associated with a private dispatch queue.
- [`NSManagedObjectContextConcurrencyType.mainQueueConcurrencyType`](nsmanagedobjectcontextconcurrencytype/mainqueueconcurrencytype.md) — Specifies that the context will be associated with the main queue.
- [`NSManagedObjectContextConcurrencyType.confinementConcurrencyType`](nsmanagedobjectcontextconcurrencytype/confinementconcurrencytype.md) — Specifies that the context will use the thread confinement pattern. *(deprecated)*

### Initializers

- [`init(rawValue:)`](nsmanagedobjectcontextconcurrencytype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a context

- [`init(_:)`](nsmanagedobjectcontext/init(__)~00a2b9.md) — Creates a context that uses the specified concurrency type.
- [`NSManagedObjectContext.ConcurrencyType`](nsmanagedobjectcontext/concurrencytype-swift.struct.md) — The concurrency types to use with a managed object context.
- [`init(concurrencyType:)`](nsmanagedobjectcontext/init(concurrencytype_)~a5e6b9.md) — Creates a context that uses the specified concurrency type. *(deprecated)*
