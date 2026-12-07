---
title: "fillPath(using:)"
path: /documentation/coregraphics/cgcontext/fillpath(using:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/fillpath(using:)
kind: method
module: Core Graphics
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fillPath(using:)

*Instance Method*

Paints the area within the current path, as determined by the specified fill rule.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func fillPath(using rule: CGPathFillRule = .winding)
```

## Parameters

- `rule`: The rule for determining which areas to treat as the interior of the path. See [`CGPathFillRule`](../cgpathfillrule.md).

  This parameter defaults to the [`CGPathFillRule.winding`](../cgpathfillrule/winding.md) rule if unspecified.

## Discussion

If the current path contains any non-closed subpaths, this method treats each subpath as if it had been closed with the [`closePath()`](closepath().md) method, then applies the specified rule to determine which areas to fill.

After filling the path, this method clears the context’s current path.

## See Also

### Drawing the Current Graphics Path

- [`drawPath(using:)`](drawpath(using_)~57146a.md) — Draws the current path using the provided drawing mode.
- [`CGPathDrawingMode`](../cgpathdrawingmode.md) — Options for rendering a path.
- [`strokePath()`](strokepath().md) — Paints a line along the current path.
