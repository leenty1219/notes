---
title: "isEOFilled"
path: /documentation/swiftui/fillstyle/iseofilled
url: https://developer.apple.com/documentation/swiftui/fillstyle/iseofilled
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# isEOFilled

*Instance Property*

A Boolean value that indicates whether to use the even-odd rule when rendering a shape.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var isEOFilled: Bool
```

## Discussion

When `isOEFilled` is `false`, the style uses the non-zero winding number rule.

## See Also

### Setting fill style properties

- [`isAntialiased`](isantialiased.md) — A Boolean value that indicates whether to apply antialiasing to the edges of a shape.
