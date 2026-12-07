---
title: "init(_:content:)"
path: /documentation/charts/chart/init(_:content:)
url: https://developer.apple.com/documentation/charts/chart/init(_:content:)
kind: init
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(_:content:)

*Initializer*

Creates a chart composed of a series of identifiable marks.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated init<Data, C>(_ data: Data, @ContentBuilder content: @escaping (Data.Element) -> C) where Content == ForEach<Data, Data.Element.ID, C>, Data : RandomAccessCollection, C : ChartContent, Data.Element : Identifiable
```

## Parameters

- `data`: A collection of data that conforms to the [`Identifiable`](../../swift/identifiable.md) protocol.
- `content`: The mark that the chart should draw for each element in the data collection.

## Discussion

This initializer wraps the data that you provide as input in an implicit [`ForEach`](../../swiftui/foreach.md) structure. If you need to represent more than one series in your chart, use [`init(content:)`](init(content_)~f6279a.md) instead.

## See Also

### Creating a chart

- [`init(content:)`](init(content_)~f6279a.md) — Creates a chart composed of any number of data series and individual marks.
- [`init(_:id:content:)`](init(__id_content_)~722060.md) — Creates a chart composed of a series of marks.
