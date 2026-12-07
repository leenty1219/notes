---
title: "unresolvedConflictVersionsOfItem(at:)"
path: /documentation/foundation/nsfileversion/unresolvedconflictversionsofitem(at:)
url: https://developer.apple.com/documentation/foundation/nsfileversion/unresolvedconflictversionsofitem(at:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# unresolvedConflictVersionsOfItem(at:)

*Type Method*

Returns an array of version objects that are currently in conflict for the specified URL.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func unresolvedConflictVersionsOfItem(at url: URL) -> [NSFileVersion]?
```

## Parameters

- `url`: The URL of the file that has associated version objects.

## Return Value

An array of `NSFileVersion` objects that represent the versions in conflict or `nil` if the file at URL does not exist.

## See Also

### Handling Version Conflicts

- [`isConflict`](isconflict.md) — A Boolean value indicating whether the contents of the version are in conflict with the contents of another version.
- [`isResolved`](isresolved.md) — A Boolean value that indicates if the version object is in conflict or not.
