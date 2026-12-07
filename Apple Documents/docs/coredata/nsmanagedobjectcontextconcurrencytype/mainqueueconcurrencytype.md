---
title: "NSManagedObjectContextConcurrencyType.mainQueueConcurrencyType"
path: /documentation/coredata/nsmanagedobjectcontextconcurrencytype/mainqueueconcurrencytype
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontextconcurrencytype/mainqueueconcurrencytype
kind: case
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSManagedObjectContextConcurrencyType.mainQueueConcurrencyType

*Case*

Specifies that the context will be associated with the main queue.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
case mainQueueConcurrencyType
```

## Mentioned in

- [Using Core Data in the background](../using-core-data-in-the-background.md)

## See Also

### Concurrency Types

- [`NSManagedObjectContextConcurrencyType.privateQueueConcurrencyType`](privatequeueconcurrencytype.md) — Specifies that the context will be associated with a private dispatch queue.
- [`NSManagedObjectContextConcurrencyType.confinementConcurrencyType`](confinementconcurrencytype.md) — Specifies that the context will use the thread confinement pattern. *(deprecated)*
