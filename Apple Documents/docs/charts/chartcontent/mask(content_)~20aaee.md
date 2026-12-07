---
title: "mask(content:)"
path: /documentation/charts/chartcontent/mask(content:)
url: https://developer.apple.com/documentation/charts/chartcontent/mask(content:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# mask(content:)

*Instance Method*

Masks chart content using the alpha channel of the specified content.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated func mask<C>(@ContentBuilder content: () -> C) -> some ChartContent where C : ChartContent

```

## Discussion

Parameter content: The content whose alpha will be applied to this item.

## See Also

### Masking and clipping

- [`clipShape(_:style:)`](clipshape(__style_)~2e1fa6.md) — Sets a clip shape for the chart content.
