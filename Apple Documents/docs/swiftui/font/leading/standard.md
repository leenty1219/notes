---
title: "Font.Leading.standard"
path: /documentation/swiftui/font/leading/standard
url: https://developer.apple.com/documentation/swiftui/font/leading/standard
kind: case
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# Font.Leading.standard

*Case*

The font’s default line spacing.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
case standard
```

## Discussion

If you modify a font to use a nonstandard line spacing like [`Font.Leading.tight`](tight.md) or [`Font.Leading.loose`](loose.md), you can use this value to return to the font’s default line spacing.

## See Also

### Getting leading line spacing options

- [`Font.Leading.loose`](loose.md) — Increased line spacing.
- [`Font.Leading.tight`](tight.md) — Reduced line spacing.
