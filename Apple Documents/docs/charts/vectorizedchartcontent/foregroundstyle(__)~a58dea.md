---
title: "foregroundStyle(_:)"
path: /documentation/charts/vectorizedchartcontent/foregroundstyle(_:)
url: https://developer.apple.com/documentation/charts/vectorizedchartcontent/foregroundstyle(_:)
kind: method
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# foregroundStyle(_:)

*Instance Method*

Represents data using a foreground style.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated func foregroundStyle(_ keyPath: KeyPath<Self.DataElement, some ShapeStyle>) -> some VectorizedChartContent<Self.DataElement>

```

## Parameters

- `keyPath`: The accessor for shape style.

## See Also

### Styling marks

- [`opacity(_:)`](opacity(__)~09a993.md)
- [`lineStyle(_:)`](linestyle(__)~c0b54b.md) — Represents data using line styles.
- [`position(by:axis:span:)`](position(by_axis_span_)~0385c5.md)
