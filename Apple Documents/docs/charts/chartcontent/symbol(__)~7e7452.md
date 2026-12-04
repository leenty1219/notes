---
title: "symbol(_:)"
path: /documentation/charts/chartcontent/symbol(_:)
url: https://developer.apple.com/documentation/charts/chartcontent/symbol(_:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# symbol(_:)

*Instance Method*

Sets a plotting symbol type for the chart content.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
nonisolated func symbol<S>(_ symbol: S) -> some ChartContent where S : ChartSymbolShape

```

## Parameters

- `symbol`: The symbol.

## See Also

### Setting symbol appearance

- [`symbol(symbol:)`](symbol(symbol_)~e65c5e.md) — Sets a SwiftUI view to use as the symbol for the chart content.
- [`symbolSize(_:)`](symbolsize(__)-7s0vk~52dce3.md) — Sets the plotting symbol size for the chart content.
- [`symbolSize(_:)`](symbolsize(__)-8dtyt~f08830.md) — Sets the plotting symbol size for the chart content according to a perceived area.
