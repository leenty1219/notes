---
title: "ChartContentBuilder"
path: /documentation/charts/chartcontentbuilder
url: https://developer.apple.com/documentation/charts/chartcontentbuilder
kind: struct
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# ChartContentBuilder

*Structure*

A result builder that you use to compose the contents of a chart.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@resultBuilder struct ChartContentBuilder
```

## Overview

This [Result Builder](https://docs.swift.org/swift-book/LanguageGuide/AdvancedOperators.html#ID630) combines any number of [`ChartContent`](chartcontent.md) instances into a single composite instance, including support for conditionals.

You don’t call the methods of the result builder directly. Instead, Swift uses them to combine the elements that you declare in any closure that has the `@ChartContentBuilder` attribute. In particular, you rely on this behavior when you declare the `content` inside a [`Chart`](chart.md) initializer like [`init(content:)`](chart/init(content_)~f6279a.md).

## Topics

### Building chart content

- [`buildBlock()`](chartcontentbuilder/buildblock().md) — Produces empty chart content.

### Building conditionally

- [`buildIf(_:)`](chartcontentbuilder/buildif(__)~8a6c2e.md) — Builds a partial result that’s conditionally present.
- [`buildEither(first:)`](chartcontentbuilder/buildeither(first_)~ccb979.md) — Builds a partial result from a condition that’s true.
- [`buildEither(second:)`](chartcontentbuilder/buildeither(second_)~3dd8df.md) — Builds a partial result from a condition that’s false.

### Building with conditional availability

- [`buildLimitedAvailability(_:)`](chartcontentbuilder/buildlimitedavailability(__)~d61a01.md) — Builds a partial result that propagates or erases type information outside a compiler-controlled availability check.

### Supporting types

- [`BuilderConditional`](builderconditional.md) — A conditional result from a result builder.

### Type Methods

- [`buildBlock(_:)`](chartcontentbuilder/buildblock(__)-51ukk~afd334.md) — Builds a result from multiple components.
- [`buildBlock(_:)`](chartcontentbuilder/buildblock(__)-797vj~8bf4a7.md) — Builds a result from a single component.
- [`buildExpression(_:)`](chartcontentbuilder/buildexpression(__)~e4634c.md)

## See Also

### Charts

- [Creating a chart using Swift Charts](creating-a-chart-using-swift-charts.md) — Make a chart by combining chart building blocks in SwiftUI.
- [Visualizing your app’s data](visualizing-your-app-s-data.md) — Build complex and interactive charts using Swift Charts.
- [`Chart`](chart.md) — A SwiftUI view that displays a chart.
- [`ChartContent`](chartcontent.md) — A type that represents the content that you draw on a chart.
- [`Plot`](plot.md) — A mechanism for grouping chart contents into a single entity.
