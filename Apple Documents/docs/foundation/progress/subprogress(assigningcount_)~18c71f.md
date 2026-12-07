---
title: "subprogress(assigningCount:)"
path: /documentation/foundation/progress/subprogress(assigningcount:)
url: https://developer.apple.com/documentation/foundation/progress/subprogress(assigningcount:)
kind: method
module: Foundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# subprogress(assigningCount:)

*Instance Method*

Returns a Subprogress which can be passed to any method that reports progress It can be then used to create a child `ProgressManager` reporting to this `Progress`

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func subprogress(assigningCount count: Int) -> Subprogress
```

## Parameters

- `count`: Number of units delegated to a child instance of `ProgressManager` which may be instantiated by `Subprogress` later when `reporter(totalCount:)` is called.

## Return Value

A `Subprogress` instance.

## Discussion

Delegates a portion of totalUnitCount to a future child `ProgressManager` instance.
