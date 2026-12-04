---
title: "draw(_:in:)"
path: /documentation/coregraphics/cgcontext/draw(_:in:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/draw(_:in:)
kind: method
module: Core Graphics
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# draw(_:in:)

*Instance Method*

Draws the contents of a layer object into the specified rectangle.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func draw(_ layer: CGLayer, in rect: CGRect)
```

## Parameters

- `layer`: The layer whose contents you want to draw.
- `rect`: The rectangle, in current user space coordinates, to draw in.

## Discussion

The contents are scaled, if necessary, to fit into the rectangle.

## See Also

### Drawing Core Graphics Layers

- [`draw(_:at:)`](draw(__at_)~6d4c92.md) — Draws the contents of a layer object at the specified point.
