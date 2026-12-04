---
title: "NSMakePoint(_:_:)"
path: /documentation/foundation/nsmakepoint(_:_:)
url: https://developer.apple.com/documentation/foundation/nsmakepoint(_:_:)
kind: func
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSMakePoint(_:_:)

*Function*

Creates a new `NSPoint` from the specified values.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func NSMakePoint(_ x: Double, _ y: Double) -> NSPoint
```

## Return Value

An `NSPoint` having the coordinates `x` and `y`.

## See Also

### Managing Points

- [`NSEqualPoints(_:_:)`](nsequalpoints(____)~30093c.md) — Returns a Boolean value that indicates whether two points are equal.
- [`NSPointFromString(_:)`](nspointfromstring(__)~fe439e.md) — Returns a point from a text-based representation.
- [`NSStringFromPoint(_:)`](nsstringfrompoint(__)~fc59f7.md) — Returns a string representation of a point.
- [`NSPointFromCGPoint(_:)`](nspointfromcgpoint(__)~24e6d2.md) — Returns an `NSPoint` typecast from a `CGPoint`.
- [`NSPointToCGPoint(_:)`](nspointtocgpoint(__)~7152ba.md) — Returns a `CGPoint` typecast from an `NSPoint`.
