---
title: "language"
path: /documentation/backgroundassets/assetpack/language
url: https://developer.apple.com/documentation/backgroundassets/assetpack/language
kind: property
module: Background Assets
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# language

*Instance Property*

The language for which this asset pack is localized.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
let language: Locale.Language?
```

## Discussion

This property is `nil` if the asset pack isn’t localized and therefore isn’t language-specific.

## See Also

### Accessing asset language

- [`Locale.Language`](../../foundation/locale/language-swift.struct.md) — A type that represents a language, as used in a locale.
