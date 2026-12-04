---
title: "stroke(_:lineWidth:)"
path: /documentation/mapkit/mapcontent/stroke(_:linewidth:)
url: https://developer.apple.com/documentation/mapkit/mapcontent/stroke(_:linewidth:)
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# stroke(_:lineWidth:)

*Instance Method*

Applies the given shape style to drawn map overlays using the line width you specify.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency func stroke(_ content: some ShapeStyle, lineWidth: CGFloat = 1) -> some MapContent

```

## Parameters

- `content`: The shape style to apply.
- `lineWidth`: The line width to draw the stroke with.

## Return Value

Returns [`MapContent`](../mapcontent.md) drawn with the [`ShapeStyle`](../../swiftui/shapestyle.md) and `lineWidth` you specified.

## See Also

### Styling the circle

- [`foregroundStyle(_:)`](foregroundstyle(__)~a58dea.md) — Specifies the shape style used to fill content in drawing map overlays.
- [`stroke(_:style:)`](stroke(__style_)~d5a032.md) — Applies the given shape style to drawn map overlays using the stroke style you specify.
- [`stroke(lineWidth:)`](stroke(linewidth_)~53dcda.md) — Applies the given stoke drawn map overlays using the line width you specify.
- [`strokeStyle(style:)`](strokestyle(style_)~9ddd22.md) — Applies the given stroke style to drawn map overlays.
