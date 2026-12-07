---
title: "scaled(by:)"
path: /documentation/swiftui/font/scaled(by:)
url: https://developer.apple.com/documentation/swiftui/font/scaled(by:)
kind: method
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# scaled(by:)

*Instance Method*

Scales the point size of the font.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func scaled(by factor: CGFloat) -> Font
```

## Discussion

Calls to scale are multiplicative, based on the size of the resolved font. For example,

```swift
Font.body
    .scaled(by: 2)
    .bold()
    .scaled(by: 3)
```

results in a bold body font 6x its usual size.
