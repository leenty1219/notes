---
title: "resolve(mergeConflicts:)"
path: /documentation/coredata/nsmergepolicy/resolve(mergeconflicts:)
url: https://developer.apple.com/documentation/coredata/nsmergepolicy/resolve(mergeconflicts:)
kind: method
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# resolve(mergeConflicts:)

*Instance Method*

Resolves the conflicts in a given list.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func resolve(mergeConflicts list: [Any]) throws
```

## Parameters

- `list`: An array of merge conflicts (instances of [`NSMergeConflict`](../nsmergeconflict.md)).

## Discussion

If you override this method in a subclass, you should typically invoke the superclass’s implementation in addition to performing your own operations.

## See Also

### Resolving a Conflict

- [`resolve(constraintConflicts:)`](resolve(constraintconflicts_)~d19eb1.md) — Resolves the conflicts in a given list.
- [`resolve(optimisticLockingConflicts:)`](resolve(optimisticlockingconflicts_)~a8ad56.md) — Resolves the conflicts in a given list.
