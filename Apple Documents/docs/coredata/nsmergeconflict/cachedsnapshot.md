---
title: "cachedSnapshot"
path: /documentation/coredata/nsmergeconflict/cachedsnapshot
url: https://developer.apple.com/documentation/coredata/nsmergeconflict/cachedsnapshot
kind: property
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# cachedSnapshot

*Instance Property*

A dictionary containing the values of the source object held in the persistent store coordinator layer.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var cachedSnapshot: [String : Any]? { get }
```

## See Also

### Accessing Merge Conflict Details

- [`sourceObject`](sourceobject.md) — The source object for the conflict.
- [`objectSnapshot`](objectsnapshot.md) — A dictionary containing the values of the source object.
- [`persistedSnapshot`](persistedsnapshot.md) — A dictionary containing the values of the source object held in the persistent store.
- [`newVersionNumber`](newversionnumber.md) — The new version number for the change.
- [`oldVersionNumber`](oldversionnumber.md) — The old version number for the change.
