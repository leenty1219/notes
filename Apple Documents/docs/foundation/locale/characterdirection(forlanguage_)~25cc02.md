---
title: "characterDirection(forLanguage:)"
path: /documentation/foundation/locale/characterdirection(forlanguage:)
url: https://developer.apple.com/documentation/foundation/locale/characterdirection(forlanguage:)
kind: method
module: Foundation
platforms: "iOS 8.0+ (deprecated 16.0), iPadOS 8.0+ (deprecated 16.0), Mac Catalyst 8.0+ (deprecated 16.0), macOS 10.10+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+, watchOS 2.0+ (deprecated 9.0)"
---

# characterDirection(forLanguage:)

*Type Method*

Returns the character direction for a specified language code.

**Availability:** iOS 8.0+ (deprecated 16.0), iPadOS 8.0+ (deprecated 16.0), Mac Catalyst 8.0+ (deprecated 16.0), macOS 10.10+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+, watchOS 2.0+ (deprecated 9.0)

```swift
static func characterDirection(forLanguage isoLangCode: String) -> Locale.LanguageDirection
```

## See Also

### Getting line and character direction for a language

- [`lineDirection(forLanguage:)`](linedirection(forlanguage_)~789d1e.md) — Returns the line direction for a specified language code. *(deprecated)*
- [`Locale.LanguageDirection`](languagedirection.md) — An alias for the standard set of language directions.
- [`NSLocale.LanguageDirection`](../nslocale/languagedirection.md) — The directions that a language may take across a page of text.
