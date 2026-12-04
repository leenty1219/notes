---
title: "symbol(by:)"
path: /documentation/charts/vectorizedchartcontent/symbol(by:)
url: https://developer.apple.com/documentation/charts/vectorizedchartcontent/symbol(by:)
kind: method
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# symbol(by:)

*Instance Method*

Represents data using different kinds of symbols.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated func symbol(by value: PlottableProjection<Self.DataElement, some Plottable>) -> some VectorizedChartContent<Self.DataElement>

```

## Parameters

- `value`: The data value. `value` must be categorial, such as `String`.

## See Also

### Setting symbol appearance

- [`symbolSize(_:)`](symbolsize(__)-12tl1~d95b89.md) — Sets the plotting symbol size for the chart content.
- [`symbolSize(_:)`](symbolsize(__)-3nwop~f13fa9.md) — Sets the plotting symbol size for the chart content according to a perceived area.
