---
title: "NSManagedObjectContextConcurrencyType.confinementConcurrencyType"
path: /documentation/coredata/nsmanagedobjectcontextconcurrencytype/confinementconcurrencytype
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontextconcurrencytype/confinementconcurrencytype
kind: case
module: Core Data
platforms: "iOS 3.0+ (deprecated 9.0), iPadOS 3.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.11), tvOS (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# NSManagedObjectContextConcurrencyType.confinementConcurrencyType

*Case*

Specifies that the context will use the thread confinement pattern.

**Availability:** iOS 3.0+ (deprecated 9.0), iPadOS 3.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.11), tvOS (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
case confinementConcurrencyType
```

## See Also

### Concurrency Types

- [`NSManagedObjectContextConcurrencyType.privateQueueConcurrencyType`](privatequeueconcurrencytype.md) — Specifies that the context will be associated with a private dispatch queue.
- [`NSManagedObjectContextConcurrencyType.mainQueueConcurrencyType`](mainqueueconcurrencytype.md) — Specifies that the context will be associated with the main queue.
