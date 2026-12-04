---
title: "numericText(countsDown:)"
path: /documentation/swiftui/contenttransition/numerictext(countsdown:)
url: https://developer.apple.com/documentation/swiftui/contenttransition/numerictext(countsdown:)
kind: method
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# numericText(countsDown:)

*Type Method*

Creates a content transition intended to be used with `Text` views displaying numeric text. In certain environments changes to the text will enable a nonstandard transition tailored to numeric characters that count up or down.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func numericText(countsDown: Bool = false) -> ContentTransition
```

## Parameters

- `countsDown`: True if the numbers represented by the text are counting downwards.

## Return Value

A new content transition.

## See Also

### Getting content transitions

- [`identity`](identity.md) — The identity content transition, which indicates that content changes shouldn’t animate.
- [`interpolate`](interpolate.md) — A content transition that indicates the views attempt to interpolate their contents during transitions, where appropriate.
- [`numericText(value:)`](numerictext(value_)~1dbbab.md) — Creates a content transition intended to be used with `Text` views displaying numbers.
- [`opacity`](opacity.md) — A content transition that indicates content fades from transparent to opaque on insertion, and from opaque to transparent on removal.
- [`symbolEffect`](symboleffect.md) — A content transition that applies the default symbol effect transition to symbol images within the inserted or removed view hierarchy. Other views are unaffected by this transition.
- [`symbolEffect(_:options:)`](symboleffect(__options_)~f213ca.md) — Creates a content transition that applies the symbol Replace animation to symbol images that it is applied to.
