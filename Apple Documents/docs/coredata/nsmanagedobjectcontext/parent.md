---
title: "parent"
path: /documentation/coredata/nsmanagedobjectcontext/parent
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/parent
kind: property
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# parent

*Instance Property*

The parent of the context.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var parent: NSManagedObjectContext? { get set }
```

## Discussion

`nil` indicates there is no parent context. For more details, see [Parent store](../nsmanagedobjectcontext.md#Parent-store).

## See Also

### Configuring a context

- [`persistentStoreCoordinator`](persistentstorecoordinator.md) — The persistent store coordinator of the context.
- [`name`](name.md) — The developer-provided name of the context.
- [`userInfo`](userinfo.md) — The user information for the context.
