---
title: "cornerRadius(_:style:)"
path: /documentation/charts/chartcontent/cornerradius(_:style:)
url: https://developer.apple.com/documentation/charts/chartcontent/cornerradius(_:style:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# cornerRadius(_:style:)

*Instance Method*

Sets the corner radius of the chart content.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated func cornerRadius(_ radius: CGFloat, style: RoundedCornerStyle = .continuous) -> some ChartContent

```

## Parameters

- `radius`: The corner radius.
- `style`: The style of the rounded corners.

## See Also

### Styling marks

- [`foregroundStyle(_:)`](foregroundstyle(__)~a58dea.md) — Sets the foreground style for the chart content.
- [`opacity(_:)`](opacity(__)~09a993.md) — Sets the opacity for the chart content.
- [`blur(radius:)`](blur(radius_)~68c9d4.md) — Applies a Gaussian blur to this chart content.
- [`lineStyle(_:)`](linestyle(__)~c0b54b.md) — Sets the style for line marks.
- [`shadow(color:radius:x:y:)`](shadow(color_radius_x_y_)~36b3d9.md) — A chart content that adds a shadow to this chart content.
- [`interpolationMethod(_:)`](interpolationmethod(__)~90facb.md) — Plots line and area marks with the interpolation method that you specify.
