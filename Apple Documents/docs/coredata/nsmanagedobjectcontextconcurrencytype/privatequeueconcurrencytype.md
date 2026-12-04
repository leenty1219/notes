---
title: "NSManagedObjectContextConcurrencyType.privateQueueConcurrencyType"
path: /documentation/coredata/nsmanagedobjectcontextconcurrencytype/privatequeueconcurrencytype
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontextconcurrencytype/privatequeueconcurrencytype
kind: case
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSManagedObjectContextConcurrencyType.privateQueueConcurrencyType

*Case*

Specifies that the context will be associated with a private dispatch queue.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
case privateQueueConcurrencyType
```

## Mentioned in

- [Using Core Data in the background](../using-core-data-in-the-background.md)

## See Also

### Concurrency Types

- [`NSManagedObjectContextConcurrencyType.mainQueueConcurrencyType`](mainqueueconcurrencytype.md) — Specifies that the context will be associated with the main queue.
- [`NSManagedObjectContextConcurrencyType.confinementConcurrencyType`](confinementconcurrencytype.md) — Specifies that the context will use the thread confinement pattern. *(deprecated)*
