---
title: "CGRectContainsPoint(_:_:)"
path: /documentation/coregraphics/cgrectcontainspoint(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgrectcontainspoint(_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGRectContainsPoint(_:_:)

*Function*

Returns whether a rectangle contains a specified point.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGRectContainsPoint(_ rect: CGRect, _ point: CGPoint) -> Bool
```

## Parameters

- `rect`: The rectangle to examine.
- `point`: The point to examine.

## Return Value

[`true`](../swift/true.md) if the rectangle is not null or empty and the point is located within the rectangle; otherwise, [`false`](../swift/false.md).

## Discussion

A point is considered inside the rectangle if its coordinates lie inside the rectangle or on the minimum X or minimum Y edge.

## See Also

### Checking for Membership

- [`CGRectContainsRect(_:_:)`](cgrectcontainsrect(____)~716bab.md) — Returns whether the first rectangle contains the second rectangle.
