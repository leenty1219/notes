---
title: "lineStyle(_:)"
path: /documentation/charts/chartcontent/linestyle(_:)
url: https://developer.apple.com/documentation/charts/chartcontent/linestyle(_:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# lineStyle(_:)

*Instance Method*

Sets the style for line marks.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated func lineStyle(_ style: StrokeStyle) -> some ChartContent

```

## Parameters

- `style`: The stroke style.

## Discussion

> **Warning**
>
> Use this `.lineStyle(_:)` overload only if you have a predefined stroke style. The provided stroke style will override default line width and line cap for line marks.

## See Also

### Styling marks

- [`foregroundStyle(_:)`](foregroundstyle(__)~a58dea.md) — Sets the foreground style for the chart content.
- [`opacity(_:)`](opacity(__)~09a993.md) — Sets the opacity for the chart content.
- [`blur(radius:)`](blur(radius_)~68c9d4.md) — Applies a Gaussian blur to this chart content.
- [`cornerRadius(_:style:)`](cornerradius(__style_)~6f2aa5.md) — Sets the corner radius of the chart content.
- [`shadow(color:radius:x:y:)`](shadow(color_radius_x_y_)~36b3d9.md) — A chart content that adds a shadow to this chart content.
- [`interpolationMethod(_:)`](interpolationmethod(__)~90facb.md) — Plots line and area marks with the interpolation method that you specify.
