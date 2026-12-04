---
title: "symbolSize(by:)"
path: /documentation/charts/vectorizedchartcontent/symbolsize(by:)
url: https://developer.apple.com/documentation/charts/vectorizedchartcontent/symbolsize(by:)
kind: method
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# symbolSize(by:)

*Instance Method*

Represents data using symbol sizes.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated func symbolSize(by value: PlottableProjection<Self.DataElement, some Plottable>) -> some VectorizedChartContent<Self.DataElement>

```

## Parameters

- `value`: The data value to encode by size.

## See Also

### Encoding data into mark characteristics

- [`foregroundStyle(by:)`](foregroundstyle(by_)~dc16c1.md) — Represents data using a foreground style.
- [`lineStyle(by:)`](linestyle(by_)~99b91b.md) — Represents data using line styles.
- [`symbol(by:)`](symbol(by_)~ca43c4.md) — Represents data using different kinds of symbols.
