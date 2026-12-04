---
title: "offset(x:yStart:yEnd:)"
path: /documentation/charts/chartcontent/offset(x:ystart:yend:)
url: https://developer.apple.com/documentation/charts/chartcontent/offset(x:ystart:yend:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# offset(x:yStart:yEnd:)

*Instance Method*

Applies an offset to the chart content.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated func offset(x: CGFloat = 0, yStart: CGFloat = 0, yEnd: CGFloat = 0) -> some ChartContent

```

## Parameters

- `x`: The horizontal offset in screen coordinates.
- `yStart`: The starting vertical offset in screen coordinates.
- `yEnd`: The ending vertical offset in screen coordinates.

## Discussion

The `yStart` and `yEnd` offset values apply only to marks that have such properties, like bar marks and line segment marks.

## See Also

### Positioning marks

- [`offset(_:)`](offset(__)~3daa2b.md) — Applies an offset that you specify as a size to the chart content.
- [`offset(x:y:)`](offset(x_y_)~ac9c78.md) — Applies a vertical and horizontal offset to the chart content.
- [`offset(xStart:xEnd:y:)`](offset(xstart_xend_y_)~c6114b.md) — Applies an offset to the chart content.
- [`offset(xStart:xEnd:yStart:yEnd:)`](offset(xstart_xend_ystart_yend_)~11a906.md) — Applies an offset to the chart content.
- [`alignsMarkStylesWithPlotArea(_:)`](alignsmarkstyleswithplotarea(__)~fc4535.md) — Aligns this item’s styles with the chart’s plot area.
