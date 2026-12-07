---
title: "mergeByPropertyObjectTrump"
path: /documentation/coredata/nsmergepolicy/mergebypropertyobjecttrump
url: https://developer.apple.com/documentation/coredata/nsmergepolicy/mergebypropertyobjecttrump
kind: property
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# mergeByPropertyObjectTrump

*Type Property*

A property-based merge policy that applies in-memory changes.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class var mergeByPropertyObjectTrump: NSMergePolicy { get }
```

## Discussion

A policy that merges conflicts between the persistent store’s version of the object and the current in-memory version by individual property, with in-memory changes trumping external changes.

## See Also

### Defining Merge Policies

- [`error`](error.md) — The default merge policy for all managed object contexts.
- [`mergeByPropertyStoreTrump`](mergebypropertystoretrump.md) — A property-based merge policy that applies external changes.
- [`overwrite`](overwrite.md) — A merge policy that overwrites the entire stored object.
- [`rollback`](rollback.md) — A merge policy that discards unsaved changes.
- [Merge Policies](../merge-policies.md) — Define standard ways to handle conflicts during a save operation.
