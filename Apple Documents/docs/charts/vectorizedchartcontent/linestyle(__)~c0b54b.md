---
title: "lineStyle(_:)"
path: /documentation/charts/vectorizedchartcontent/linestyle(_:)
url: https://developer.apple.com/documentation/charts/vectorizedchartcontent/linestyle(_:)
kind: method
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# lineStyle(_:)

*Instance Method*

Represents data using line styles.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated func lineStyle(_ style: KeyPath<Self.DataElement, StrokeStyle>) -> some VectorizedChartContent<Self.DataElement>

```

## Parameters

- `style`: The keyPath accessor for shape style.

## See Also

### Styling marks

- [`foregroundStyle(_:)`](foregroundstyle(__)~a58dea.md) — Represents data using a foreground style.
- [`opacity(_:)`](opacity(__)~09a993.md)
- [`position(by:axis:span:)`](position(by_axis_span_)~0385c5.md)
