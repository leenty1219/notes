---
title: "blur(radius:)"
path: /documentation/charts/chartcontent/blur(radius:)
url: https://developer.apple.com/documentation/charts/chartcontent/blur(radius:)
kind: method
module: Swift Charts
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+"
---

# blur(radius:)

*Instance Method*

Applies a Gaussian blur to this chart content.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+

```swift
nonisolated func blur(radius: CGFloat) -> some ChartContent

```

## Parameters

- `radius`: The radial size of the blur. A blur is more diffuse when its radius is large.

## See Also

### Styling marks

- [`foregroundStyle(_:)`](foregroundstyle(__)~a58dea.md) — Sets the foreground style for the chart content.
- [`opacity(_:)`](opacity(__)~09a993.md) — Sets the opacity for the chart content.
- [`cornerRadius(_:style:)`](cornerradius(__style_)~6f2aa5.md) — Sets the corner radius of the chart content.
- [`lineStyle(_:)`](linestyle(__)~c0b54b.md) — Sets the style for line marks.
- [`shadow(color:radius:x:y:)`](shadow(color_radius_x_y_)~36b3d9.md) — A chart content that adds a shadow to this chart content.
- [`interpolationMethod(_:)`](interpolationmethod(__)~90facb.md) — Plots line and area marks with the interpolation method that you specify.
