---
title: "init(_:)"
path: /documentation/coredata/nsmanagedobjectcontext/init(_:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/init(_:)
kind: init
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# init(_:)

*Initializer*

Creates a context that uses the specified concurrency type.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
nonisolated convenience init(_ type: NSManagedObjectContext.ConcurrencyType)
```

## Parameters

- `type`: The context’s concurrency type. For possible values, see [`NSManagedObjectContext.ConcurrencyType`](concurrencytype-swift.struct.md).

## Discussion

For more information, see [Concurrency](../nsmanagedobjectcontext.md#Concurrency).

## See Also

### Creating a context

- [`NSManagedObjectContext.ConcurrencyType`](concurrencytype-swift.struct.md) — The concurrency types to use with a managed object context.
- [`init(concurrencyType:)`](init(concurrencytype_)~a5e6b9.md) — Creates a context that uses the specified concurrency type. *(deprecated)*
- [`NSManagedObjectContextConcurrencyType`](../nsmanagedobjectcontextconcurrencytype.md) — The concurrency types you can use with a managed object context.
