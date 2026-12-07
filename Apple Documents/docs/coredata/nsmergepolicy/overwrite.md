---
title: "overwrite"
path: /documentation/coredata/nsmergepolicy/overwrite
url: https://developer.apple.com/documentation/coredata/nsmergepolicy/overwrite
kind: property
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# overwrite

*Type Property*

A merge policy that overwrites the entire stored object.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class var overwrite: NSMergePolicy { get }
```

## Discussion

This policy merges conflicts between the persistent store’s version of the object and the current in-memory version by saving the entire in-memory object to the persistent store.

## See Also

### Defining Merge Policies

- [`error`](error.md) — The default merge policy for all managed object contexts.
- [`mergeByPropertyStoreTrump`](mergebypropertystoretrump.md) — A property-based merge policy that applies external changes.
- [`mergeByPropertyObjectTrump`](mergebypropertyobjecttrump.md) — A property-based merge policy that applies in-memory changes.
- [`rollback`](rollback.md) — A merge policy that discards unsaved changes.
- [Merge Policies](../merge-policies.md) — Define standard ways to handle conflicts during a save operation.
