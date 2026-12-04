---
title: "sourceObject"
path: /documentation/coredata/nsmergeconflict/sourceobject
url: https://developer.apple.com/documentation/coredata/nsmergeconflict/sourceobject
kind: property
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# sourceObject

*Instance Property*

The source object for the conflict.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var sourceObject: NSManagedObject { get }
```

## See Also

### Accessing Merge Conflict Details

- [`objectSnapshot`](objectsnapshot.md) — A dictionary containing the values of the source object.
- [`cachedSnapshot`](cachedsnapshot.md) — A dictionary containing the values of the source object held in the persistent store coordinator layer.
- [`persistedSnapshot`](persistedsnapshot.md) — A dictionary containing the values of the source object held in the persistent store.
- [`newVersionNumber`](newversionnumber.md) — The new version number for the change.
- [`oldVersionNumber`](oldversionnumber.md) — The old version number for the change.
