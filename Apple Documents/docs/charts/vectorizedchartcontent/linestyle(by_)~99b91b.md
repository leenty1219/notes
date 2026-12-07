---
title: "lineStyle(by:)"
path: /documentation/charts/vectorizedchartcontent/linestyle(by:)
url: https://developer.apple.com/documentation/charts/vectorizedchartcontent/linestyle(by:)
kind: method
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# lineStyle(by:)

*Instance Method*

Represents data using line styles.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated func lineStyle(by value: PlottableProjection<Self.DataElement, some Plottable>) -> some VectorizedChartContent<Self.DataElement>

```

## Parameters

- `value`: The keyPath accessor for the data value that encodes the line style.

## See Also

### Encoding data into mark characteristics

- [`foregroundStyle(by:)`](foregroundstyle(by_)~dc16c1.md) — Represents data using a foreground style.
- [`symbol(by:)`](symbol(by_)~ca43c4.md) — Represents data using different kinds of symbols.
- [`symbolSize(by:)`](symbolsize(by_)~c04041.md) — Represents data using symbol sizes.
