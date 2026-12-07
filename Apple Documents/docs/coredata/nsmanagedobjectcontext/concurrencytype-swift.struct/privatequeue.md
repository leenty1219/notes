---
title: "privateQueue"
path: /documentation/coredata/nsmanagedobjectcontext/concurrencytype-swift.struct/privatequeue
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/concurrencytype-swift.struct/privatequeue
kind: property
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# privateQueue

*Type Property*

A concurrency type where the context performs its tasks on a private queue.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
static let privateQueue: NSManagedObjectContext.ConcurrencyType
```

## See Also

### Concurrency Types

- [`mainQueue`](mainqueue.md) — A concurrency type where the context performs its tasks on the main queue.
