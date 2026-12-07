---
title: "strokeStyle(style:)"
path: /documentation/mapkit/mapcontent/strokestyle(style:)
url: https://developer.apple.com/documentation/mapkit/mapcontent/strokestyle(style:)
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# strokeStyle(style:)

*Instance Method*

Applies the given stroke style to drawn map overlays.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency func strokeStyle(style: StrokeStyle) -> some MapContent

```

## Parameters

- `style`: The stroke style to apply.

## Return Value

Returns [`MapContent`](../mapcontent.md) with overlays drawn with the [`StrokeStyle`](../../swiftui/strokestyle.md) you specified.

## See Also

### Styling the circle

- [`foregroundStyle(_:)`](foregroundstyle(__)~a58dea.md) — Specifies the shape style used to fill content in drawing map overlays.
- [`stroke(_:lineWidth:)`](stroke(__linewidth_)~a42702.md) — Applies the given shape style to drawn map overlays using the line width you specify.
- [`stroke(_:style:)`](stroke(__style_)~d5a032.md) — Applies the given shape style to drawn map overlays using the stroke style you specify.
- [`stroke(lineWidth:)`](stroke(linewidth_)~53dcda.md) — Applies the given stoke drawn map overlays using the line width you specify.
