---
title: "symbolSize(_:)"
path: /documentation/charts/vectorizedchartcontent/symbolsize(_:)-12tl1
url: https://developer.apple.com/documentation/charts/vectorizedchartcontent/symbolsize(_:)-12tl1
kind: method
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# symbolSize(_:)

*Instance Method*

Sets the plotting symbol size for the chart content.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated func symbolSize(_ size: KeyPath<Self.DataElement, CGSize>) -> some VectorizedChartContent<Self.DataElement>

```

## Parameters

- `size`: The symbol’s bounding box’s dimensions.

## See Also

### Setting symbol appearance

- [`symbol(by:)`](symbol(by_)~ca43c4.md) — Represents data using different kinds of symbols.
- [`symbolSize(_:)`](symbolsize(__)-3nwop~f13fa9.md) — Sets the plotting symbol size for the chart content according to a perceived area.
