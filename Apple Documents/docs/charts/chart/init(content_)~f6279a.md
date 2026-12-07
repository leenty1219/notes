---
title: "init(content:)"
path: /documentation/charts/chart/init(content:)
url: https://developer.apple.com/documentation/charts/chart/init(content:)
kind: init
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(content:)

*Initializer*

Creates a chart composed of any number of data series and individual marks.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated init(@ContentBuilder content: () -> Content)
```

## Parameters

- `content`: A chart content builder that returns the marks that the chart should draw.

## Discussion

This initializer draws the marks that you specify in the `content` input. You can provide individual marks, or marks produced by one or more [`ForEach`](../../swiftui/foreach.md) constructs, or any combination of these. As a convenience when you have exactly one `ForEach` in your chart’s content, you can use either the [`init(_:content:)`](init(__content_)~c2c4c8.md) or [`init(_:id:content:)`](init(__id_content_)~722060.md) initializer instead, either of which wraps the content in an implicit `ForEach`.

## See Also

### Creating a chart

- [`init(_:content:)`](init(__content_)~c2c4c8.md) — Creates a chart composed of a series of identifiable marks.
- [`init(_:id:content:)`](init(__id_content_)~722060.md) — Creates a chart composed of a series of marks.
