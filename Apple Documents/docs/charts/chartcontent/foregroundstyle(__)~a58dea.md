---
title: "foregroundStyle(_:)"
path: /documentation/charts/chartcontent/foregroundstyle(_:)
url: https://developer.apple.com/documentation/charts/chartcontent/foregroundstyle(_:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# foregroundStyle(_:)

*Instance Method*

Sets the foreground style for the chart content.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated func foregroundStyle<S>(_ style: S) -> some ChartContent where S : ShapeStyle

```

## Parameters

- `style`: The shape style.

## See Also

### Styling marks

- [`opacity(_:)`](opacity(__)~09a993.md) — Sets the opacity for the chart content.
- [`blur(radius:)`](blur(radius_)~68c9d4.md) — Applies a Gaussian blur to this chart content.
- [`cornerRadius(_:style:)`](cornerradius(__style_)~6f2aa5.md) — Sets the corner radius of the chart content.
- [`lineStyle(_:)`](linestyle(__)~c0b54b.md) — Sets the style for line marks.
- [`shadow(color:radius:x:y:)`](shadow(color_radius_x_y_)~36b3d9.md) — A chart content that adds a shadow to this chart content.
- [`interpolationMethod(_:)`](interpolationmethod(__)~90facb.md) — Plots line and area marks with the interpolation method that you specify.
