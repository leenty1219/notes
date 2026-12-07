---
title: "rollback"
path: /documentation/coredata/nsmergepolicy/rollback
url: https://developer.apple.com/documentation/coredata/nsmergepolicy/rollback
kind: property
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# rollback

*Type Property*

A merge policy that discards unsaved changes.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class var rollback: NSMergePolicy { get }
```

## Discussion

This policy merges conflicts between the persistent store’s version of the object and the current in-memory version by discarding unsaved changes.

## See Also

### Defining Merge Policies

- [`error`](error.md) — The default merge policy for all managed object contexts.
- [`mergeByPropertyStoreTrump`](mergebypropertystoretrump.md) — A property-based merge policy that applies external changes.
- [`mergeByPropertyObjectTrump`](mergebypropertyobjecttrump.md) — A property-based merge policy that applies in-memory changes.
- [`overwrite`](overwrite.md) — A merge policy that overwrites the entire stored object.
- [Merge Policies](../merge-policies.md) — Define standard ways to handle conflicts during a save operation.
