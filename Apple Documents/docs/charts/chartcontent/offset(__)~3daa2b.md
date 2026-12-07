---
title: "offset(_:)"
path: /documentation/charts/chartcontent/offset(_:)
url: https://developer.apple.com/documentation/charts/chartcontent/offset(_:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# offset(_:)

*Instance Method*

Applies an offset that you specify as a size to the chart content.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated func offset(_ value: CGSize) -> some ChartContent

```

## Parameters

- `value`: The offset distance in screen coordinates.

## See Also

### Positioning marks

- [`offset(x:y:)`](offset(x_y_)~ac9c78.md) — Applies a vertical and horizontal offset to the chart content.
- [`offset(x:yStart:yEnd:)`](offset(x_ystart_yend_)~79a8ce.md) — Applies an offset to the chart content.
- [`offset(xStart:xEnd:y:)`](offset(xstart_xend_y_)~c6114b.md) — Applies an offset to the chart content.
- [`offset(xStart:xEnd:yStart:yEnd:)`](offset(xstart_xend_ystart_yend_)~11a906.md) — Applies an offset to the chart content.
- [`alignsMarkStylesWithPlotArea(_:)`](alignsmarkstyleswithplotarea(__)~fc4535.md) — Aligns this item’s styles with the chart’s plot area.
