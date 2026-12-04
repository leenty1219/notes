---
title: "persistedSnapshot"
path: /documentation/coredata/nsmergeconflict/persistedsnapshot
url: https://developer.apple.com/documentation/coredata/nsmergeconflict/persistedsnapshot
kind: property
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# persistedSnapshot

*Instance Property*

A dictionary containing the values of the source object held in the persistent store.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var persistedSnapshot: [String : Any]? { get }
```

## See Also

### Accessing Merge Conflict Details

- [`sourceObject`](sourceobject.md) — The source object for the conflict.
- [`objectSnapshot`](objectsnapshot.md) — A dictionary containing the values of the source object.
- [`cachedSnapshot`](cachedsnapshot.md) — A dictionary containing the values of the source object held in the persistent store coordinator layer.
- [`newVersionNumber`](newversionnumber.md) — The new version number for the change.
- [`oldVersionNumber`](oldversionnumber.md) — The old version number for the change.
