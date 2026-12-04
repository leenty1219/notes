---
title: "custom(_:size:)"
path: /documentation/swiftui/font/custom(_:size:)
url: https://developer.apple.com/documentation/swiftui/font/custom(_:size:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# custom(_:size:)

*Type Method*

Create a custom font with the given `name` and `size` that scales with the body text style.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static func custom(_ name: String, size: CGFloat) -> Font
```

## Mentioned in

- [Applying custom fonts to text](../applying-custom-fonts-to-text.md)

## See Also

### Creating custom fonts

- [`custom(_:fixedSize:)`](custom(__fixedsize_)~44a3f9.md) — Create a custom font with the given `name` and a fixed `size` that does not scale with Dynamic Type.
- [`custom(_:size:relativeTo:)`](custom(__size_relativeto_)~8e8389.md) — Create a custom font with the given `name` and `size` that scales relative to the given `textStyle`.
