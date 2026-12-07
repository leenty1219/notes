---
title: "NSPointFromString(_:)"
path: /documentation/foundation/nspointfromstring(_:)
url: https://developer.apple.com/documentation/foundation/nspointfromstring(_:)
kind: func
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSPointFromString(_:)

*Function*

Returns a point from a text-based representation.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func NSPointFromString(_ aString: String) -> NSPoint
```

## Parameters

- `aString`: A string of the form “{x, y}”.

## Return Value

If `aString` is of the form “{x, y}” an `NSPoint` structure that uses x and y as the x and y coordinates, in that order.

## Discussion

If `aString` only contains a single number, it is used as the x coordinate. If `aString` does not contain any numbers, returns an `NSPoint` object whose x and y coordinates are both 0.

## See Also

### Managing Points

- [`NSEqualPoints(_:_:)`](nsequalpoints(____)~30093c.md) — Returns a Boolean value that indicates whether two points are equal.
- [`NSMakePoint(_:_:)`](nsmakepoint(____)~94f043.md) — Creates a new `NSPoint` from the specified values.
- [`NSStringFromPoint(_:)`](nsstringfrompoint(__)~fc59f7.md) — Returns a string representation of a point.
- [`NSPointFromCGPoint(_:)`](nspointfromcgpoint(__)~24e6d2.md) — Returns an `NSPoint` typecast from a `CGPoint`.
- [`NSPointToCGPoint(_:)`](nspointtocgpoint(__)~7152ba.md) — Returns a `CGPoint` typecast from an `NSPoint`.
