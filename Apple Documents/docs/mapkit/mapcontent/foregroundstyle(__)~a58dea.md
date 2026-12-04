---
title: "foregroundStyle(_:)"
path: /documentation/mapkit/mapcontent/foregroundstyle(_:)
url: https://developer.apple.com/documentation/mapkit/mapcontent/foregroundstyle(_:)
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# foregroundStyle(_:)

*Instance Method*

Specifies the shape style used to fill content in drawing map overlays.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency func foregroundStyle(_ content: some ShapeStyle) -> some MapContent

```

## Parameters

- `content`: The shape style to apply to the overlay.

## Return Value

Returns [`MapContent`](../mapcontent.md) with the foreground style you specified.

## See Also

### Styling the circle

- [`stroke(_:lineWidth:)`](stroke(__linewidth_)~a42702.md) — Applies the given shape style to drawn map overlays using the line width you specify.
- [`stroke(_:style:)`](stroke(__style_)~d5a032.md) — Applies the given shape style to drawn map overlays using the stroke style you specify.
- [`stroke(lineWidth:)`](stroke(linewidth_)~53dcda.md) — Applies the given stoke drawn map overlays using the line width you specify.
- [`strokeStyle(style:)`](strokestyle(style_)~9ddd22.md) — Applies the given stroke style to drawn map overlays.
