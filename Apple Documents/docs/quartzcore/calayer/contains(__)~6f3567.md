---
title: "contains(_:)"
path: /documentation/quartzcore/calayer/contains(_:)
url: https://developer.apple.com/documentation/quartzcore/calayer/contains(_:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# contains(_:)

*Instance Method*

Returns whether the receiver contains a specified point.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func contains(_ p: CGPoint) -> Bool
```

## Parameters

- `p`: A point in the receiver’s coordinate system.

## Return Value

[`true`](../../swift/true.md) if the bounds of the layer contains the point.

## See Also

### Hit testing

- [`hitTest(_:)`](hittest(__)~114960.md) — Returns the farthest descendant of the receiver in the layer hierarchy (including itself) that contains the specified point.
