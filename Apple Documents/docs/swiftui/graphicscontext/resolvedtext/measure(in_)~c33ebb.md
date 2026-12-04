---
title: "measure(in:)"
path: /documentation/swiftui/graphicscontext/resolvedtext/measure(in:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/resolvedtext/measure(in:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# measure(in:)

*Instance Method*

Measures the size of the resolved text for a given area into which the text should be placed.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func measure(in size: CGSize) -> CGSize
```

## Parameters

- `size`: The area to place the [`Text`](../../text.md) view in.

## See Also

### Getting the text properties

- [`firstBaseline(in:)`](firstbaseline(in_)~ebd05b.md) — Gets the distance from the first line’s ascender to its baseline.
- [`lastBaseline(in:)`](lastbaseline(in_)~5b562a.md) — Gets the distance from the first line’s ascender to the last line’s baseline.
- [`shading`](shading.md) — The shading to fill uncolored text regions with.
