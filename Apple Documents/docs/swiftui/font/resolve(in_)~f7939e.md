---
title: "resolve(in:)"
path: /documentation/swiftui/font/resolve(in:)
url: https://developer.apple.com/documentation/swiftui/font/resolve(in:)
kind: method
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# resolve(in:)

*Instance Method*

Evaluates this font to a resolved font given the current context.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func resolve(in context: Font.Context) -> Font.Resolved
```

## Discussion

The system resolves a font’s value at the time it uses the font in a given environment’s context because [`Font`](../font.md) is a late-binding token.

> **See Also**
>
> [`fontResolutionContext`](../environmentvalues/fontresolutioncontext.md)
