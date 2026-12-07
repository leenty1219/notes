---
title: "draw(_:at:)"
path: /documentation/coregraphics/cgcontext/draw(_:at:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/draw(_:at:)
kind: method
module: Core Graphics
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# draw(_:at:)

*Instance Method*

Draws the contents of a layer object at the specified point.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func draw(_ layer: CGLayer, at point: CGPoint)
```

## Parameters

- `layer`: The layer whose contents you want to draw.
- `point`: The location, in current user space coordinates, to use as the origin for the drawing.

## Discussion

Calling this method is equivalent to calling the [`draw(_:in:)`](draw(__in_)~38d64b.md) method with a rectangle whose origin is the specified point and whose size matches that of the specified layer.

## See Also

### Drawing Core Graphics Layers

- [`draw(_:in:)`](draw(__in_)~38d64b.md) — Draws the contents of a layer object into the specified rectangle.
