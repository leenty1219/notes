---
title: "CGRectGetHeight(_:)"
path: /documentation/coregraphics/cgrectgetheight(_:)
url: https://developer.apple.com/documentation/coregraphics/cgrectgetheight(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGRectGetHeight(_:)

*Function*

Returns the height of a rectangle.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGRectGetHeight(_ rect: CGRect) -> CGFloat
```

## Parameters

- `rect`: The rectangle to examine.

## Return Value

The height of the specified rectangle.

## Discussion

Regardless of whether the height is stored in the [`CGRect`](../corefoundation/cgrect.md) data structure as a positive or negative number, this function returns the height as if the rectangle were standardized. That is, the result is never a negative number.

## See Also

### Getting Height and Width

- [`CGRectGetWidth(_:)`](cgrectgetwidth(__)~bbcafc.md) — Returns the width of a rectangle.
