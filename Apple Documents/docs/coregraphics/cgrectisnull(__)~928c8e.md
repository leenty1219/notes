---
title: "CGRectIsNull(_:)"
path: /documentation/coregraphics/cgrectisnull(_:)
url: https://developer.apple.com/documentation/coregraphics/cgrectisnull(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGRectIsNull(_:)

*Function*

Returns whether the rectangle is equal to the null rectangle.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGRectIsNull(_ rect: CGRect) -> Bool
```

## Parameters

- `rect`: The rectangle to examine.

## Return Value

[`true`](../swift/true.md) if the specified rectangle is null; otherwise, [`false`](../swift/false.md).

## Discussion

A null rectangle is the equivalent of an empty set. For example, the result of intersecting two disjoint rectangles is a null rectangle. A null rectangle cannot be drawn and interacts with other rectangles in special ways.

## See Also

### Checking Rectangle Characteristics

- [`CGRectIsEmpty(_:)`](cgrectisempty(__)~1753a4.md) — Returns whether a rectangle has zero width or height, or is a null rectangle.
- [`CGRectIsInfinite(_:)`](cgrectisinfinite(__)~77c49d.md) — Returns whether a rectangle is infinite.
