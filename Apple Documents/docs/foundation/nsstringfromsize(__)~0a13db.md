---
title: "NSStringFromSize(_:)"
path: /documentation/foundation/nsstringfromsize(_:)
url: https://developer.apple.com/documentation/foundation/nsstringfromsize(_:)
kind: func
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSStringFromSize(_:)

*Function*

Returns a string representation of a size.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func NSStringFromSize(_ aSize: NSSize) -> String
```

## Return Value

A string of the form “{a, b}”, where a and b are the width and height, respectively, of `aSize`.

## See Also

### Managing Sizes

- [`NSEqualSizes(_:_:)`](nsequalsizes(____)~07fe6d.md) — Returns a Boolean that indicates whether two size values are equal.
- [`NSMakeSize(_:_:)`](nsmakesize(____)~b8670d.md) — Returns a new `NSSize` from the specified values.
- [`NSSizeFromString(_:)`](nssizefromstring(__)~949c82.md) — Returns an `NSSize` from a text-based representation.
- [`NSSizeFromCGSize(_:)`](nssizefromcgsize(__)~08dade.md) — Returns an `NSSize` typecast from a `CGSize`.
- [`NSSizeToCGSize(_:)`](nssizetocgsize(__)~3ee1f7.md) — Returns a `CGSize` typecast from an `NSSize`.
