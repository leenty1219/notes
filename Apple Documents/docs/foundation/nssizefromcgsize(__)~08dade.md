---
title: "NSSizeFromCGSize(_:)"
path: /documentation/foundation/nssizefromcgsize(_:)
url: https://developer.apple.com/documentation/foundation/nssizefromcgsize(_:)
kind: func
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSSizeFromCGSize(_:)

*Function*

Returns an `NSSize` typecast from a `CGSize`.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func NSSizeFromCGSize(_ cgsize: CGSize) -> NSSize
```

## Return Value

An `NSSize` typecast from a `CGSize`.

## See Also

### Related Documentation

- [`NSRectFromCGRect(_:)`](nsrectfromcgrect(__)~eea5d9.md) — Returns an `NSRect` typecast from a `CGRect`.
- [`NSPointFromCGPoint(_:)`](nspointfromcgpoint(__)~24e6d2.md) — Returns an `NSPoint` typecast from a `CGPoint`.

### Managing Sizes

- [`NSEqualSizes(_:_:)`](nsequalsizes(____)~07fe6d.md) — Returns a Boolean that indicates whether two size values are equal.
- [`NSMakeSize(_:_:)`](nsmakesize(____)~b8670d.md) — Returns a new `NSSize` from the specified values.
- [`NSSizeFromString(_:)`](nssizefromstring(__)~949c82.md) — Returns an `NSSize` from a text-based representation.
- [`NSStringFromSize(_:)`](nsstringfromsize(__)~0a13db.md) — Returns a string representation of a size.
- [`NSSizeToCGSize(_:)`](nssizetocgsize(__)~3ee1f7.md) — Returns a `CGSize` typecast from an `NSSize`.
