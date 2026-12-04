---
title: "opacity(_:)"
path: /documentation/charts/vectorizedchartcontent/opacity(_:)
url: https://developer.apple.com/documentation/charts/vectorizedchartcontent/opacity(_:)
kind: method
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# opacity(_:)

*Instance Method*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated func opacity(_ keyPath: KeyPath<Self.DataElement, CGFloat>) -> some VectorizedChartContent<Self.DataElement>

```

## Parameters

- `keyPath`: Points to a value between 0 (fully transparent) and 1 (fully opaque).

## See Also

### Styling marks

- [`foregroundStyle(_:)`](foregroundstyle(__)~a58dea.md) — Represents data using a foreground style.
- [`lineStyle(_:)`](linestyle(__)~c0b54b.md) — Represents data using line styles.
- [`position(by:axis:span:)`](position(by_axis_span_)~0385c5.md)
