---
title: "position(by:axis:span:)"
path: /documentation/charts/vectorizedchartcontent/position(by:axis:span:)
url: https://developer.apple.com/documentation/charts/vectorizedchartcontent/position(by:axis:span:)
kind: method
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# position(by:axis:span:)

*Instance Method*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated func position(by value: PlottableProjection<Self.DataElement, some Plottable>, axis: Axis? = nil, span: MarkDimension = .automatic) -> some VectorizedChartContent<Self.DataElement>

```

## See Also

### Styling marks

- [`foregroundStyle(_:)`](foregroundstyle(__)~a58dea.md) — Represents data using a foreground style.
- [`opacity(_:)`](opacity(__)~09a993.md)
- [`lineStyle(_:)`](linestyle(__)~c0b54b.md) — Represents data using line styles.
