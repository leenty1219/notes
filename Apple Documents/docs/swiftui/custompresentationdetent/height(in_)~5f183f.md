---
title: "height(in:)"
path: /documentation/swiftui/custompresentationdetent/height(in:)
url: https://developer.apple.com/documentation/swiftui/custompresentationdetent/height(in:)
kind: method
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# height(in:)

*Type Method*

Calculates and returns a height based on the context.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func height(in context: Self.Context) -> CGFloat?
```

## Parameters

- `context`: Information that can help to determine the height of the detent.

## Return Value

The height of the detent, or `nil` if the detent should be inactive based on the `context` input.

## See Also

### Getting the height

- [`CustomPresentationDetent.Context`](context.md) — Information that you can use to calculate the height of a custom detent.
