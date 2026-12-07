---
title: "alignsMarkStylesWithPlotArea(_:)"
path: /documentation/charts/chartcontent/alignsmarkstyleswithplotarea(_:)
url: https://developer.apple.com/documentation/charts/chartcontent/alignsmarkstyleswithplotarea(_:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# alignsMarkStylesWithPlotArea(_:)

*Instance Method*

Aligns this item’s styles with the chart’s plot area.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated func alignsMarkStylesWithPlotArea(_ aligns: Bool = true) -> some ChartContent

```

## Parameters

- `aligns`: A Boolean value that indicates whether to align this item’s styles with the plotting area.

## Discussion

Marks map unit-point coordinates within the plot area’s bounds.

## See Also

### Positioning marks

- [`offset(_:)`](offset(__)~3daa2b.md) — Applies an offset that you specify as a size to the chart content.
- [`offset(x:y:)`](offset(x_y_)~ac9c78.md) — Applies a vertical and horizontal offset to the chart content.
- [`offset(x:yStart:yEnd:)`](offset(x_ystart_yend_)~79a8ce.md) — Applies an offset to the chart content.
- [`offset(xStart:xEnd:y:)`](offset(xstart_xend_y_)~c6114b.md) — Applies an offset to the chart content.
- [`offset(xStart:xEnd:yStart:yEnd:)`](offset(xstart_xend_ystart_yend_)~11a906.md) — Applies an offset to the chart content.
