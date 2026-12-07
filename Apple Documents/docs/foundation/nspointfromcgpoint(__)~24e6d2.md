---
title: "NSPointFromCGPoint(_:)"
path: /documentation/foundation/nspointfromcgpoint(_:)
url: https://developer.apple.com/documentation/foundation/nspointfromcgpoint(_:)
kind: func
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSPointFromCGPoint(_:)

*Function*

Returns an `NSPoint` typecast from a `CGPoint`.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func NSPointFromCGPoint(_ cgpoint: CGPoint) -> NSPoint
```

## Return Value

An `NSPoint` typecast from a `CGPoint`.

## See Also

### Related Documentation

- [`NSRectFromCGRect(_:)`](nsrectfromcgrect(__)~eea5d9.md) — Returns an `NSRect` typecast from a `CGRect`.
- [`NSSizeFromCGSize(_:)`](nssizefromcgsize(__)~08dade.md) — Returns an `NSSize` typecast from a `CGSize`.

### Managing Points

- [`NSEqualPoints(_:_:)`](nsequalpoints(____)~30093c.md) — Returns a Boolean value that indicates whether two points are equal.
- [`NSMakePoint(_:_:)`](nsmakepoint(____)~94f043.md) — Creates a new `NSPoint` from the specified values.
- [`NSPointFromString(_:)`](nspointfromstring(__)~fe439e.md) — Returns a point from a text-based representation.
- [`NSStringFromPoint(_:)`](nsstringfrompoint(__)~fc59f7.md) — Returns a string representation of a point.
- [`NSPointToCGPoint(_:)`](nspointtocgpoint(__)~7152ba.md) — Returns a `CGPoint` typecast from an `NSPoint`.
