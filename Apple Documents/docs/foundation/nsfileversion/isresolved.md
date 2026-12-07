---
title: "isResolved"
path: /documentation/foundation/nsfileversion/isresolved
url: https://developer.apple.com/documentation/foundation/nsfileversion/isresolved
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isResolved

*Instance Property*

A Boolean value that indicates if the version object is in conflict or not.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isResolved: Bool { get set }
```

## Discussion

When the system detects a conflict involving versions of a file, it sets this property to [`false`](../../swift/false.md) to indicate an unresolved conflict. After you resolve the conflict, set this property to [`true`](../../swift/true.md) to tell the system it is resolved; you must then remove any versions of the file that are no longer useful.

> **Important**
>
>  If you do not explicitly remove versions of a file that are no longer useful, iCloud continues to sync them to all a user’s devices and those versions continue to consume user iCloud quota.

To remove an unused version of a file, call the [`remove()`](remove().md) method. To remove all unused versions of a file, call the [`removeOtherVersionsOfItem(at:)`](removeotherversionsofitem(at_)~670240.md) method.

> **Important**
>
>  Never set the value of this property to [`false`](../../swift/false.md). If you do, the system raises an exception.

Resolving a conflict causes the file version object to be removed from any reports about conflicting versions, such as those returned by the [`unresolvedConflictVersionsOfItem(at:)`](unresolvedconflictversionsofitem(at_)~af4795.md) method.

## See Also

### Handling Version Conflicts

- [`isConflict`](isconflict.md) — A Boolean value indicating whether the contents of the version are in conflict with the contents of another version.
- [`unresolvedConflictVersionsOfItem(at:)`](unresolvedconflictversionsofitem(at_)~af4795.md) — Returns an array of version objects that are currently in conflict for the specified URL.
