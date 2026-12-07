---
title: "Plot"
path: /documentation/charts/plot
url: https://developer.apple.com/documentation/charts/plot
kind: struct
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# Plot

*Structure*

A mechanism for grouping chart contents into a single entity.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@MainActor @preconcurrency struct Plot<Content> where Content : ChartContent
```

## Topics

### Initializers

- [`init(content:)`](plot/init(content_)~f6279a.md)

## Relationships

### Conforms To

- [`ChartContent`](chartcontent.md) — A type that represents the content that you draw on a chart.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Charts

- [Creating a chart using Swift Charts](creating-a-chart-using-swift-charts.md) — Make a chart by combining chart building blocks in SwiftUI.
- [Visualizing your app’s data](visualizing-your-app-s-data.md) — Build complex and interactive charts using Swift Charts.
- [`Chart`](chart.md) — A SwiftUI view that displays a chart.
- [`ChartContent`](chartcontent.md) — A type that represents the content that you draw on a chart.
- [`ChartContentBuilder`](chartcontentbuilder.md) — A result builder that you use to compose the contents of a chart.
