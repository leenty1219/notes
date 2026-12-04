---
title: "CGRectIsInfinite(_:)"
path: /documentation/coregraphics/cgrectisinfinite(_:)
url: https://developer.apple.com/documentation/coregraphics/cgrectisinfinite(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGRectIsInfinite(_:)

*Function*

Returns whether a rectangle is infinite.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGRectIsInfinite(_ rect: CGRect) -> Bool
```

## Parameters

- `rect`: The rectangle to examine.

## Return Value

Returns [`true`](../swift/true.md) if the specified rectangle is infinite; otherwise, [`false`](../swift/false.md).

## Discussion

An infinite rectangle is one that has no defined bounds. Infinite rectangles can be created as output from a tiling filter. For example, the Core Image framework perspective tile filter creates an image whose extent is described by an infinite rectangle.

## See Also

### Checking Rectangle Characteristics

- [`CGRectIsEmpty(_:)`](cgrectisempty(__)~1753a4.md) — Returns whether a rectangle has zero width or height, or is a null rectangle.
- [`CGRectIsNull(_:)`](cgrectisnull(__)~928c8e.md) — Returns whether the rectangle is equal to the null rectangle.
