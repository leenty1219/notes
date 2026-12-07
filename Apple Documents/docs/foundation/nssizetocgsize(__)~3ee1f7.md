---
title: "NSSizeToCGSize(_:)"
path: /documentation/foundation/nssizetocgsize(_:)
url: https://developer.apple.com/documentation/foundation/nssizetocgsize(_:)
kind: func
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSSizeToCGSize(_:)

*Function*

Returns a `CGSize` typecast from an `NSSize`.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func NSSizeToCGSize(_ nssize: NSSize) -> CGSize
```

## Return Value

A `CGSize` typecast from an `NSSize`.

## See Also

### Related Documentation

- [`NSPointToCGPoint(_:)`](nspointtocgpoint(__)~7152ba.md) — Returns a `CGPoint` typecast from an `NSPoint`.
- [`NSRectToCGRect(_:)`](nsrecttocgrect(__)~b5cfa2.md) — Returns a `CGRect` typecast from an `NSRect`.

### Managing Sizes

- [`NSEqualSizes(_:_:)`](nsequalsizes(____)~07fe6d.md) — Returns a Boolean that indicates whether two size values are equal.
- [`NSMakeSize(_:_:)`](nsmakesize(____)~b8670d.md) — Returns a new `NSSize` from the specified values.
- [`NSSizeFromString(_:)`](nssizefromstring(__)~949c82.md) — Returns an `NSSize` from a text-based representation.
- [`NSStringFromSize(_:)`](nsstringfromsize(__)~0a13db.md) — Returns a string representation of a size.
- [`NSSizeFromCGSize(_:)`](nssizefromcgsize(__)~08dade.md) — Returns an `NSSize` typecast from a `CGSize`.
