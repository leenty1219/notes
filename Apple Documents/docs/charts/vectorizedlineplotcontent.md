---
title: "VectorizedLinePlotContent"
path: /documentation/charts/vectorizedlineplotcontent
url: https://developer.apple.com/documentation/charts/vectorizedlineplotcontent
kind: struct
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# VectorizedLinePlotContent

*Structure*

An opaque vectorized chart content type.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
@MainActor @preconcurrency struct VectorizedLinePlotContent<Data> where Data : RandomAccessCollection
```

## Overview

Don’t use this type directly. Swift Charts automatically instantiates and consumes values of this type.

## Relationships

### Conforms To

- [`ChartContent`](chartcontent.md) — A type that represents the content that you draw on a chart.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`VectorizedChartContent`](vectorizedchartcontent.md) — A generic type that represents content conveyed via a chart.

## See Also

### Supporting types

- [`body`](chartcontent/body-swift.property.md) — The content and behavior of the chart content.
- [`FunctionLinePlotContent`](functionlineplotcontent.md)
