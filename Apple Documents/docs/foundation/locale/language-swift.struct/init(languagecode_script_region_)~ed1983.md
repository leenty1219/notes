---
title: "init(languageCode:script:region:)"
path: /documentation/foundation/locale/language-swift.struct/init(languagecode:script:region:)
url: https://developer.apple.com/documentation/foundation/locale/language-swift.struct/init(languagecode:script:region:)
kind: init
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(languageCode:script:region:)

*Initializer*

Creates a language from a given language code, script, and region.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(languageCode: Locale.LanguageCode? = nil, script: Locale.Script? = nil, region: Locale.Region? = nil)
```

## Parameters

- `languageCode`: A language code, typically created from a two- or three-letter language code specified by ISO 639.
- `script`: The script to use for the new locale components instance.
- `region`: The region to use for the new components instance.

## See Also

### Creating a language

- [`init(identifier:)`](init(identifier_)~f2299b.md) — Creates a language from an identifier.
- [`init(components:)`](init(components_)~16439c.md) — Creates a language from its component values.
- [`Locale.Language.Components`](components.md) — A type that identifies a language by its various components.
