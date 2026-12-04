---
title: "symbol(symbol:)"
path: /documentation/charts/chartcontent/symbol(symbol:)
url: https://developer.apple.com/documentation/charts/chartcontent/symbol(symbol:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# symbol(symbol:)

*Instance Method*

Sets a SwiftUI view to use as the symbol for the chart content.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated func symbol<V>(@ViewBuilder symbol: () -> V) -> some ChartContent where V : View

```

## Parameters

- `symbol`: The view to use as the plotting symbol.

## See Also

### Setting symbol appearance

- [`symbol(_:)`](symbol(__)~7e7452.md) — Sets a plotting symbol type for the chart content.
- [`symbolSize(_:)`](symbolsize(__)-7s0vk~52dce3.md) — Sets the plotting symbol size for the chart content.
- [`symbolSize(_:)`](symbolsize(__)-8dtyt~f08830.md) — Sets the plotting symbol size for the chart content according to a perceived area.
