---
title: "NSMakeSize(_:_:)"
path: /documentation/foundation/nsmakesize(_:_:)
url: https://developer.apple.com/documentation/foundation/nsmakesize(_:_:)
kind: func
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSMakeSize(_:_:)

*Function*

Returns a new `NSSize` from the specified values.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func NSMakeSize(_ w: Double, _ h: Double) -> NSSize
```

## Return Value

An `NSSize` having the specified `width` and `height`.

## See Also

### Managing Sizes

- [`NSEqualSizes(_:_:)`](nsequalsizes(____)~07fe6d.md) — Returns a Boolean that indicates whether two size values are equal.
- [`NSSizeFromString(_:)`](nssizefromstring(__)~949c82.md) — Returns an `NSSize` from a text-based representation.
- [`NSStringFromSize(_:)`](nsstringfromsize(__)~0a13db.md) — Returns a string representation of a size.
- [`NSSizeFromCGSize(_:)`](nssizefromcgsize(__)~08dade.md) — Returns an `NSSize` typecast from a `CGSize`.
- [`NSSizeToCGSize(_:)`](nssizetocgsize(__)~3ee1f7.md) — Returns a `CGSize` typecast from an `NSSize`.
