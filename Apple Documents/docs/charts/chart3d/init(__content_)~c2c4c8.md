---
title: "init(_:content:)"
path: /documentation/charts/chart3d/init(_:content:)
url: https://developer.apple.com/documentation/charts/chart3d/init(_:content:)
kind: init
module: Swift Charts
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# init(_:content:)

*Initializer*

Creates a 3D chart composed of a series of identifiable marks.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
nonisolated init<Data, C>(_ data: Data, @Chart3DContentBuilder content: @escaping (Data.Element) -> C) where Content == ForEach<Data, Data.Element.ID, C>, Data : RandomAccessCollection, C : Chart3DContent, Data.Element : Identifiable
```

## Parameters

- `data`: A collection of data that conforms to the [`Identifiable`](../../swift/identifiable.md) protocol.
- `content`: The mark that the chart should draw for each element in the data collection.

## Discussion

This initializer wraps the data that you provide as input in an implicit [`ForEach`](../../swiftui/foreach.md) structure. If you need to represent more than one series in your chart, use [`init(content:)`](init(content_)~f6279a.md) instead.

## See Also

### Creating 3D charts

- [`init(_:id:content:)`](init(__id_content_)~722060.md) — Creates a 3D chart composed of a series of marks.
- [`init(content:)`](init(content_)~f6279a.md)
