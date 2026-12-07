---
title: "NSSize"
path: /documentation/foundation/nssize
url: https://developer.apple.com/documentation/foundation/nssize
kind: typealias
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSSize

*Type Alias*

A two-dimensional size.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
typealias NSSize = CGSize
```

## Discussion

Normally, the values of `width` and `height` are non-negative. The functions that create an `NSSize` structure do not prevent you from setting a negative value for these attributes. If the value of `width` or `height` is negative, however, the behavior of some methods may be undefined.

### Special Considerations

Prior to OS X v10.5 the width and height were represented by `float` values rather than `CGFloat` values.

When building for 64 bit systems, or building 32 bit like 64 bit, `NSSize` is typedef’d to `CGSize`.

## Topics

### Managing Sizes

- [`NSEqualSizes(_:_:)`](nsequalsizes(____)~07fe6d.md) — Returns a Boolean that indicates whether two size values are equal.
- [`NSMakeSize(_:_:)`](nsmakesize(____)~b8670d.md) — Returns a new `NSSize` from the specified values.
- [`NSSizeFromString(_:)`](nssizefromstring(__)~949c82.md) — Returns an `NSSize` from a text-based representation.
- [`NSStringFromSize(_:)`](nsstringfromsize(__)~0a13db.md) — Returns a string representation of a size.
- [`NSSizeFromCGSize(_:)`](nssizefromcgsize(__)~08dade.md) — Returns an `NSSize` typecast from a `CGSize`.
- [`NSSizeToCGSize(_:)`](nssizetocgsize(__)~3ee1f7.md) — Returns a `CGSize` typecast from an `NSSize`.

### Zero Constant

- [`NSZeroSize`](nszerosize.md) — An `NSSize` structure set to `0` in both dimensions.

### Related Types

- [`NSSizeArray`](nssizearray.md) — Type indicating a parameter is an array of `NSSize` structures.
- [`NSSizePointer`](nssizepointer.md) — Type indicating parameter is a pointer to an `NSSize` structure.

## See Also

### Geometry

- [`CGFloat`](../corefoundation/cgfloat-swift.struct.md) — The basic type for floating-point scalar values in Core Graphics and related frameworks.
- [`NSPoint`](nspoint.md) — A point in a Cartesian coordinate system.
- [`NSRect`](nsrect.md) — A rectangle.
- [`AffineTransform`](affinetransform.md) — A graphics coordinate transformation.
- [`NSEdgeInsets`](nsedgeinsets.md) — A description of the distance between the edges of two rectangles.
