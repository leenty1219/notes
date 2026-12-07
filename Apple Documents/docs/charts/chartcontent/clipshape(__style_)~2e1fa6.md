---
title: "clipShape(_:style:)"
path: /documentation/charts/chartcontent/clipshape(_:style:)
url: https://developer.apple.com/documentation/charts/chartcontent/clipshape(_:style:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# clipShape(_:style:)

*Instance Method*

Sets a clip shape for the chart content.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated func clipShape(_ shape: some Shape, style: FillStyle = FillStyle()) -> some ChartContent

```

## Parameters

- `shape`: The clip shape. The shape fills each mark’s frame.
- `style`: The fill to use when rasterizing the shape.

## See Also

### Masking and clipping

- [`mask(content:)`](mask(content_)~20aaee.md) — Masks chart content using the alpha channel of the specified content.
