---
title: "stroke(_:style:)"
path: /documentation/mapkit/mapcontent/stroke(_:style:)
url: https://developer.apple.com/documentation/mapkit/mapcontent/stroke(_:style:)
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# stroke(_:style:)

*Instance Method*

Applies the given shape style to drawn map overlays using the stroke style you specify.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency func stroke(_ content: some ShapeStyle, style: StrokeStyle) -> some MapContent

```

## Parameters

- `content`: The shape style to apply.
- `style`: The stroke style to apply.

## See Also

### Styling the circle

- [`foregroundStyle(_:)`](foregroundstyle(__)~a58dea.md) — Specifies the shape style used to fill content in drawing map overlays.
- [`stroke(_:lineWidth:)`](stroke(__linewidth_)~a42702.md) — Applies the given shape style to drawn map overlays using the line width you specify.
- [`stroke(lineWidth:)`](stroke(linewidth_)~53dcda.md) — Applies the given stoke drawn map overlays using the line width you specify.
- [`strokeStyle(style:)`](strokestyle(style_)~9ddd22.md) — Applies the given stroke style to drawn map overlays.
