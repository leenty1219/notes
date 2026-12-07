---
title: "custom(_:fixedSize:)"
path: /documentation/swiftui/font/custom(_:fixedsize:)
url: https://developer.apple.com/documentation/swiftui/font/custom(_:fixedsize:)
kind: method
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# custom(_:fixedSize:)

*Type Method*

Create a custom font with the given `name` and a fixed `size` that does not scale with Dynamic Type.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
static func custom(_ name: String, fixedSize: CGFloat) -> Font
```

## See Also

### Creating custom fonts

- [`custom(_:size:relativeTo:)`](custom(__size_relativeto_)~8e8389.md) — Create a custom font with the given `name` and `size` that scales relative to the given `textStyle`.
- [`custom(_:size:)`](custom(__size_)~bad5e5.md) — Create a custom font with the given `name` and `size` that scales with the body text style.
