---
title: "CGRectIsEmpty(_:)"
path: /documentation/coregraphics/cgrectisempty(_:)
url: https://developer.apple.com/documentation/coregraphics/cgrectisempty(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGRectIsEmpty(_:)

*Function*

Returns whether a rectangle has zero width or height, or is a null rectangle.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGRectIsEmpty(_ rect: CGRect) -> Bool
```

## Parameters

- `rect`: The rectangle to examine.

## Return Value

[`true`](../swift/true.md) if the specified rectangle is empty; otherwise, [`false`](../swift/false.md).

## Discussion

An empty rectangle is either a null rectangle or a valid rectangle with zero height or width.

## See Also

### Checking Rectangle Characteristics

- [`CGRectIsNull(_:)`](cgrectisnull(__)~928c8e.md) — Returns whether the rectangle is equal to the null rectangle.
- [`CGRectIsInfinite(_:)`](cgrectisinfinite(__)~77c49d.md) — Returns whether a rectangle is infinite.
