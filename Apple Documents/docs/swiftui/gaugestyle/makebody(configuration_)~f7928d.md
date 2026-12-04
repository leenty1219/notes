---
title: "makeBody(configuration:)"
path: /documentation/swiftui/gaugestyle/makebody(configuration:)
url: https://developer.apple.com/documentation/swiftui/gaugestyle/makebody(configuration:)
kind: method
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# makeBody(configuration:)

*Instance Method*

Creates a view representing the body of a gauge.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
@ContentBuilder @MainActor @preconcurrency func makeBody(configuration: Self.Configuration) -> Self.Body
```

## Parameters

- `configuration`: The properties to apply to the gauge instance.

## Discussion

The system calls this modifier on each instance of gauge within a view hierarchy where this style is the current gauge style.

## See Also

### Creating custom gauge styles

- [`GaugeStyle.Configuration`](configuration.md) — The properties of a gauge instance.
- [`Body`](body.md) — A view representing the body of a gauge.
