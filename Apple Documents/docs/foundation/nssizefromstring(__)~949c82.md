---
title: "NSSizeFromString(_:)"
path: /documentation/foundation/nssizefromstring(_:)
url: https://developer.apple.com/documentation/foundation/nssizefromstring(_:)
kind: func
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSSizeFromString(_:)

*Function*

Returns an `NSSize` from a text-based representation.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func NSSizeFromString(_ aString: String) -> NSSize
```

## Discussion

Scans `aString` for two numbers which are used as the width and height, in that order, to create an `NSSize` struct. If `aString` only contains a single number, it is used as the width. The `aString` argument should be formatted like the output of [`NSStringFromSize(_:)`](nsstringfromsize(__)~0a13db.md), for example, `@"{10,20}"`. If `aString` does not contain any numbers, this function returns an `NSSize` struct whose width and height are both `0`.

## See Also

### Managing Sizes

- [`NSEqualSizes(_:_:)`](nsequalsizes(____)~07fe6d.md) — Returns a Boolean that indicates whether two size values are equal.
- [`NSMakeSize(_:_:)`](nsmakesize(____)~b8670d.md) — Returns a new `NSSize` from the specified values.
- [`NSStringFromSize(_:)`](nsstringfromsize(__)~0a13db.md) — Returns a string representation of a size.
- [`NSSizeFromCGSize(_:)`](nssizefromcgsize(__)~08dade.md) — Returns an `NSSize` typecast from a `CGSize`.
- [`NSSizeToCGSize(_:)`](nssizetocgsize(__)~3ee1f7.md) — Returns a `CGSize` typecast from an `NSSize`.
