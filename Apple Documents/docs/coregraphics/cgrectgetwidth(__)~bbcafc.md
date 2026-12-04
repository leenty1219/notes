---
title: "CGRectGetWidth(_:)"
path: /documentation/coregraphics/cgrectgetwidth(_:)
url: https://developer.apple.com/documentation/coregraphics/cgrectgetwidth(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGRectGetWidth(_:)

*Function*

Returns the width of a rectangle.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGRectGetWidth(_ rect: CGRect) -> CGFloat
```

## Parameters

- `rect`: The rectangle to examine.

## Return Value

The width of the specified rectangle.

## Discussion

Regardless of whether the width is stored in the [`CGRect`](../corefoundation/cgrect.md) data structure as a positive or negative number, this function returns the width as if the rectangle were standardized.  That is, the result is never a negative number.

## See Also

### Getting Height and Width

- [`CGRectGetHeight(_:)`](cgrectgetheight(__)~4589d7.md) — Returns the height of a rectangle.
