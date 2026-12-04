---
title: "subprogress(assigningCount:)"
path: /documentation/foundation/progressmanager/subprogress(assigningcount:)
url: https://developer.apple.com/documentation/foundation/progressmanager/subprogress(assigningcount:)
kind: method
module: Foundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# subprogress(assigningCount:)

*Instance Method*

Returns a `Subprogress` representing a portion of `self` which can be passed to any method that reports progress.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
final func subprogress(assigningCount portionOfParentTotal: Int) -> Subprogress
```

## Parameters

- `portionOfParentTotal`: The portion of `totalCount` to be delegated to the `Subprogress`.

## Return Value

A `Subprogress` instance.

## Discussion

If the `Subprogress` is not converted into a `ProgressManager` (for example, due to an error or early return), then the assigned count is marked as completed in the parent `ProgressManager`.
