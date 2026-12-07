---
title: "BuilderConditional"
path: /documentation/charts/builderconditional
url: https://developer.apple.com/documentation/charts/builderconditional
kind: struct
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# BuilderConditional

*Structure*

A conditional result from a result builder.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@frozen struct BuilderConditional<TrueContent, FalseContent>
```

## Overview

Don’t use this type directly. The result builders defined by the framework, like [`ChartContentBuilder`](chartcontentbuilder.md) and [`AxisContentBuilder`](axiscontentbuilder.md), use it as part of the building process.

## Relationships

### Conforms To

- [`AxisContent`](axiscontent.md) — A type that represents the elements you use to build a chart’s axes.
- [`AxisMark`](axismark.md) — A type that serves as the basic building block for the elements of an axis.
- [`Chart3DContent`](chart3dcontent.md) — A type that represents the three-dimensional content that you draw on a chart.
- [`ChartContent`](chartcontent.md) — A type that represents the content that you draw on a chart.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
