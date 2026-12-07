---
title: "init(concurrencyType:)"
path: /documentation/coredata/nsmanagedobjectcontext/init(concurrencytype:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/init(concurrencytype:)
kind: init
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(concurrencyType:)

*Initializer*

Creates a context that uses the specified concurrency type.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init(concurrencyType ct: NSManagedObjectContextConcurrencyType)
```

## Parameters

- `ct`: The context’s concurrency type. For possible values, see [`NSManagedObjectContextConcurrencyType`](../nsmanagedobjectcontextconcurrencytype.md).

## Mentioned in

- [Using Core Data in the background](../using-core-data-in-the-background.md)

## Discussion

For more information, see [Concurrency](../nsmanagedobjectcontext.md#Concurrency).

## See Also

### Creating a context

- [`init(_:)`](init(__)~00a2b9.md) — Creates a context that uses the specified concurrency type.
- [`NSManagedObjectContext.ConcurrencyType`](concurrencytype-swift.struct.md) — The concurrency types to use with a managed object context.
- [`NSManagedObjectContextConcurrencyType`](../nsmanagedobjectcontextconcurrencytype.md) — The concurrency types you can use with a managed object context.
