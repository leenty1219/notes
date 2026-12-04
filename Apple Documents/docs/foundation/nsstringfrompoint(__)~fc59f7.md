---
title: "NSStringFromPoint(_:)"
path: /documentation/foundation/nsstringfrompoint(_:)
url: https://developer.apple.com/documentation/foundation/nsstringfrompoint(_:)
kind: func
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSStringFromPoint(_:)

*Function*

Returns a string representation of a point.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func NSStringFromPoint(_ aPoint: NSPoint) -> String
```

## Parameters

- `aPoint`: A point structure.

## Return Value

A string of the form “{a, b}”, where a and b are the x and y coordinates of `aPoint`.

## See Also

### Managing Points

- [`NSEqualPoints(_:_:)`](nsequalpoints(____)~30093c.md) — Returns a Boolean value that indicates whether two points are equal.
- [`NSMakePoint(_:_:)`](nsmakepoint(____)~94f043.md) — Creates a new `NSPoint` from the specified values.
- [`NSPointFromString(_:)`](nspointfromstring(__)~fe439e.md) — Returns a point from a text-based representation.
- [`NSPointFromCGPoint(_:)`](nspointfromcgpoint(__)~24e6d2.md) — Returns an `NSPoint` typecast from a `CGPoint`.
- [`NSPointToCGPoint(_:)`](nspointtocgpoint(__)~7152ba.md) — Returns a `CGPoint` typecast from an `NSPoint`.
