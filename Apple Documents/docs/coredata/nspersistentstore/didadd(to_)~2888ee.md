---
title: "didAdd(to:)"
path: /documentation/coredata/nspersistentstore/didadd(to:)
url: https://developer.apple.com/documentation/coredata/nspersistentstore/didadd(to:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# didAdd(to:)

*Instance Method*

Invoked after the persistent store has been added to the persistent store coordinator.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func didAdd(to coordinator: NSPersistentStoreCoordinator)
```

## Parameters

- `coordinator`: The persistent store coordinator to which the receiver was added.

## Discussion

The default implementation does nothing. You can override this method in a subclass in order to perform any kind of setup necessary before the load method is invoked.

## See Also

### Responding to the Store Life Cycle

- [`willRemove(from:)`](willremove(from_)~6d4a2b.md) — Invoked before the persistent store is removed from the persistent store coordinator.
