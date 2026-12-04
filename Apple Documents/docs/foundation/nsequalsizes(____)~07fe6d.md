---
title: "NSEqualSizes(_:_:)"
path: /documentation/foundation/nsequalsizes(_:_:)
url: https://developer.apple.com/documentation/foundation/nsequalsizes(_:_:)
kind: func
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSEqualSizes(_:_:)

*Function*

Returns a Boolean that indicates whether two size values are equal.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func NSEqualSizes(_ aSize: NSSize, _ bSize: NSSize) -> Bool
```

## Return Value

[`true`](../swift/true.md) if `aSize` and `bSize` are identical, otherwise [`false`](../swift/false.md).

## See Also

### Managing Sizes

- [`NSMakeSize(_:_:)`](nsmakesize(____)~b8670d.md) — Returns a new `NSSize` from the specified values.
- [`NSSizeFromString(_:)`](nssizefromstring(__)~949c82.md) — Returns an `NSSize` from a text-based representation.
- [`NSStringFromSize(_:)`](nsstringfromsize(__)~0a13db.md) — Returns a string representation of a size.
- [`NSSizeFromCGSize(_:)`](nssizefromcgsize(__)~08dade.md) — Returns an `NSSize` typecast from a `CGSize`.
- [`NSSizeToCGSize(_:)`](nssizetocgsize(__)~3ee1f7.md) — Returns a `CGSize` typecast from an `NSSize`.
