---
title: "lineStyle(by:)"
path: /documentation/charts/chartcontent/linestyle(by:)
url: https://developer.apple.com/documentation/charts/chartcontent/linestyle(by:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# lineStyle(by:)

*Instance Method*

Represents data using line styles.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated func lineStyle<D>(by value: PlottableValue<D>) -> some ChartContent where D : Plottable

```

## Parameters

- `value`: The data value.

## See Also

### Encoding data into mark characteristics

- [`foregroundStyle(by:)`](foregroundstyle(by_)~dc16c1.md) — Represents data using a foreground style.
- [`position(by:axis:span:)`](position(by_axis_span_)~0385c5.md) — Represents data using position.
- [`symbol(by:)`](symbol(by_)~ca43c4.md) — Represents data using different kinds of symbols.
- [`symbolSize(by:)`](symbolsize(by_)~c04041.md) — Represents data using symbol sizes.
