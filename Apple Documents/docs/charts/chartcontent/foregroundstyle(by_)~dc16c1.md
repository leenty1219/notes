---
title: "foregroundStyle(by:)"
path: /documentation/charts/chartcontent/foregroundstyle(by:)
url: https://developer.apple.com/documentation/charts/chartcontent/foregroundstyle(by:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# foregroundStyle(by:)

*Instance Method*

Represents data using a foreground style.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated func foregroundStyle<D>(by value: PlottableValue<D>) -> some ChartContent where D : Plottable

```

## Parameters

- `value`: The data value to encode using foreground style.

## Mentioned in

- [Creating a chart using Swift Charts](../creating-a-chart-using-swift-charts.md)

## See Also

### Encoding data into mark characteristics

- [`lineStyle(by:)`](linestyle(by_)~99b91b.md) — Represents data using line styles.
- [`position(by:axis:span:)`](position(by_axis_span_)~0385c5.md) — Represents data using position.
- [`symbol(by:)`](symbol(by_)~ca43c4.md) — Represents data using different kinds of symbols.
- [`symbolSize(by:)`](symbolsize(by_)~c04041.md) — Represents data using symbol sizes.
