---
title: "NSManagedObjectContext.ConcurrencyType"
path: /documentation/coredata/nsmanagedobjectcontext/concurrencytype-swift.struct
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/concurrencytype-swift.struct
kind: struct
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# NSManagedObjectContext.ConcurrencyType

*Structure*

The concurrency types to use with a managed object context.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
struct ConcurrencyType
```

## Topics

### Concurrency Types

- [`mainQueue`](concurrencytype-swift.struct/mainqueue.md) — A concurrency type where the context performs its tasks on the main queue.
- [`privateQueue`](concurrencytype-swift.struct/privatequeue.md) — A concurrency type where the context performs its tasks on a private queue.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.

## See Also

### Creating a context

- [`init(_:)`](init(__)~00a2b9.md) — Creates a context that uses the specified concurrency type.
- [`init(concurrencyType:)`](init(concurrencytype_)~a5e6b9.md) — Creates a context that uses the specified concurrency type. *(deprecated)*
- [`NSManagedObjectContextConcurrencyType`](../nsmanagedobjectcontextconcurrencytype.md) — The concurrency types you can use with a managed object context.
