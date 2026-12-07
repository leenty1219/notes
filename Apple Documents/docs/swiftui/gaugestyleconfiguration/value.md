---
title: "value"
path: /documentation/swiftui/gaugestyleconfiguration/value
url: https://developer.apple.com/documentation/swiftui/gaugestyleconfiguration/value
kind: property
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# value

*Instance Property*

The current value of the gauge.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
var value: Double
```

## Discussion

The valid range is  `0.0...1.0`.

## See Also

### Setting the value

- [`currentValueLabel`](currentvaluelabel-swift.property.md) — A view that describes the current value.
- [`GaugeStyleConfiguration.CurrentValueLabel`](currentvaluelabel-swift.struct.md) — A type-erased value label of a gauge that contains the current value.
- [`GaugeStyleConfiguration.MarkedValueLabel`](markedvaluelabel.md) — A type-erased label describing a specific value of a gauge.
