---
title: "CGRectContainsRect(_:_:)"
path: /documentation/coregraphics/cgrectcontainsrect(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgrectcontainsrect(_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGRectContainsRect(_:_:)

*Function*

Returns whether the first rectangle contains the second rectangle.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGRectContainsRect(_ rect1: CGRect, _ rect2: CGRect) -> Bool
```

## Parameters

- `rect1`: The rectangle to examine for containment of the rectangle passed in `rect2`.
- `rect2`: The rectangle to examine for being contained in the rectangle passed in `rect1`.

## Return Value

[`true`](../swift/true.md) if the rectangle specified by `rect2` is contained in the rectangle passed in `rect1`; otherwise, [`false`](../swift/false.md). The first rectangle contains the second if the union of the two rectangles is equal to the first rectangle.

## See Also

### Checking for Membership

- [`CGRectContainsPoint(_:_:)`](cgrectcontainspoint(____)~59032c.md) — Returns whether a rectangle contains a specified point.
