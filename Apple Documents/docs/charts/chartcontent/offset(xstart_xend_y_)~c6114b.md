---
title: "offset(xStart:xEnd:y:)"
path: /documentation/charts/chartcontent/offset(xstart:xend:y:)
url: https://developer.apple.com/documentation/charts/chartcontent/offset(xstart:xend:y:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# offset(xStart:xEnd:y:)

*Instance Method*

Applies an offset to the chart content.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated func offset(xStart: CGFloat = 0, xEnd: CGFloat = 0, y: CGFloat = 0) -> some ChartContent

```

## Parameters

- `xStart`: The starting horizontal offset in screen coordinates.
- `xEnd`: The ending horizontal offset in screen coordinates.
- `y`: The vertical offset in screen coordinates.

## Discussion

The `xStart` and `xEnd` offset values apply only to marks that have such properties, like bar marks and line segment marks.

## See Also

### Positioning marks

- [`offset(_:)`](offset(__)~3daa2b.md) — Applies an offset that you specify as a size to the chart content.
- [`offset(x:y:)`](offset(x_y_)~ac9c78.md) — Applies a vertical and horizontal offset to the chart content.
- [`offset(x:yStart:yEnd:)`](offset(x_ystart_yend_)~79a8ce.md) — Applies an offset to the chart content.
- [`offset(xStart:xEnd:yStart:yEnd:)`](offset(xstart_xend_ystart_yend_)~11a906.md) — Applies an offset to the chart content.
- [`alignsMarkStylesWithPlotArea(_:)`](alignsmarkstyleswithplotarea(__)~fc4535.md) — Aligns this item’s styles with the chart’s plot area.
