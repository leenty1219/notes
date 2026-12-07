---
title: "symbolEffect(_:options:)"
path: /documentation/swiftui/contenttransition/symboleffect(_:options:)
url: https://developer.apple.com/documentation/swiftui/contenttransition/symboleffect(_:options:)
kind: method
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# symbolEffect(_:options:)

*Type Method*

Creates a content transition that applies the symbol Replace animation to symbol images that it is applied to.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static func symbolEffect<T>(_ effect: T, options: SymbolEffectOptions = .default) -> ContentTransition where T : ContentTransitionSymbolEffect, T : SymbolEffect
```

## Parameters

- `effect`: The symbol effect value.
- `options`: A set of options that configure how effects apply to symbol-based images.

## Return Value

A new content transition.

## See Also

### Getting content transitions

- [`identity`](identity.md) — The identity content transition, which indicates that content changes shouldn’t animate.
- [`interpolate`](interpolate.md) — A content transition that indicates the views attempt to interpolate their contents during transitions, where appropriate.
- [`numericText(countsDown:)`](numerictext(countsdown_)~c6a81f.md) — Creates a content transition intended to be used with `Text` views displaying numeric text. In certain environments changes to the text will enable a nonstandard transition tailored to numeric characters that count up or down.
- [`numericText(value:)`](numerictext(value_)~1dbbab.md) — Creates a content transition intended to be used with `Text` views displaying numbers.
- [`opacity`](opacity.md) — A content transition that indicates content fades from transparent to opaque on insertion, and from opaque to transparent on removal.
- [`symbolEffect`](symboleffect.md) — A content transition that applies the default symbol effect transition to symbol images within the inserted or removed view hierarchy. Other views are unaffected by this transition.
