---
title: "NSEqualPoints(_:_:)"
path: /documentation/foundation/nsequalpoints(_:_:)
url: https://developer.apple.com/documentation/foundation/nsequalpoints(_:_:)
kind: func
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSEqualPoints(_:_:)

*Function*

Returns a Boolean value that indicates whether two points are equal.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func NSEqualPoints(_ aPoint: NSPoint, _ bPoint: NSPoint) -> Bool
```

## Return Value

[`true`](../swift/true.md) if the two points `aPoint` and `bPoint` are identical, otherwise [`false`](../swift/false.md).

## See Also

### Managing Points

- [`NSMakePoint(_:_:)`](nsmakepoint(____)~94f043.md) — Creates a new `NSPoint` from the specified values.
- [`NSPointFromString(_:)`](nspointfromstring(__)~fe439e.md) — Returns a point from a text-based representation.
- [`NSStringFromPoint(_:)`](nsstringfrompoint(__)~fc59f7.md) — Returns a string representation of a point.
- [`NSPointFromCGPoint(_:)`](nspointfromcgpoint(__)~24e6d2.md) — Returns an `NSPoint` typecast from a `CGPoint`.
- [`NSPointToCGPoint(_:)`](nspointtocgpoint(__)~7152ba.md) — Returns a `CGPoint` typecast from an `NSPoint`.
