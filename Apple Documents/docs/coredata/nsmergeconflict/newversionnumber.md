---
title: "newVersionNumber"
path: /documentation/coredata/nsmergeconflict/newversionnumber
url: https://developer.apple.com/documentation/coredata/nsmergeconflict/newversionnumber
kind: property
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# newVersionNumber

*Instance Property*

The new version number for the change.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var newVersionNumber: Int { get }
```

## Discussion

A new version number of 0 means the object was deleted and the corresponding snapshot is `nil`.

## See Also

### Accessing Merge Conflict Details

- [`sourceObject`](sourceobject.md) — The source object for the conflict.
- [`objectSnapshot`](objectsnapshot.md) — A dictionary containing the values of the source object.
- [`cachedSnapshot`](cachedsnapshot.md) — A dictionary containing the values of the source object held in the persistent store coordinator layer.
- [`persistedSnapshot`](persistedsnapshot.md) — A dictionary containing the values of the source object held in the persistent store.
- [`oldVersionNumber`](oldversionnumber.md) — The old version number for the change.
