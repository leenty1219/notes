---
title: "shadow(color:radius:x:y:)"
path: /documentation/charts/chartcontent/shadow(color:radius:x:y:)
url: https://developer.apple.com/documentation/charts/chartcontent/shadow(color:radius:x:y:)
kind: method
module: Swift Charts
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+"
---

# shadow(color:radius:x:y:)

*Instance Method*

A chart content that adds a shadow to this chart content.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+

```swift
nonisolated func shadow(color: Color = Color(.sRGBLinear, white: 0, opacity: 0.33), radius: CGFloat, x: CGFloat = 0, y: CGFloat = 0) -> some ChartContent

```

## Parameters

- `color`: The shadow’s color.
- `radius`: A measure of how much to blur the shadow. Larger values result in more blur.
- `x`: An amount to offset the shadow horizontally.
- `y`: An amount to offset the shadow vertically.

## See Also

### Styling marks

- [`foregroundStyle(_:)`](foregroundstyle(__)~a58dea.md) — Sets the foreground style for the chart content.
- [`opacity(_:)`](opacity(__)~09a993.md) — Sets the opacity for the chart content.
- [`blur(radius:)`](blur(radius_)~68c9d4.md) — Applies a Gaussian blur to this chart content.
- [`cornerRadius(_:style:)`](cornerradius(__style_)~6f2aa5.md) — Sets the corner radius of the chart content.
- [`lineStyle(_:)`](linestyle(__)~c0b54b.md) — Sets the style for line marks.
- [`interpolationMethod(_:)`](interpolationmethod(__)~90facb.md) — Plots line and area marks with the interpolation method that you specify.
