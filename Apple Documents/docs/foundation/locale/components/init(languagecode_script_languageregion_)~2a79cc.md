---
title: "init(languageCode:script:languageRegion:)"
path: /documentation/foundation/locale/components/init(languagecode:script:languageregion:)
url: https://developer.apple.com/documentation/foundation/locale/components/init(languagecode:script:languageregion:)
kind: init
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(languageCode:script:languageRegion:)

*Initializer*

Creates a locale components instance with the specified language code, script, and region identifier.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(languageCode: Locale.LanguageCode? = nil, script: Locale.Script? = nil, languageRegion: Locale.Region? = nil)
```

## Parameters

- `languageCode`: A language code, typically created from a two- or three-letter language code specified by ISO 639.
- `script`: The script to use for the new locale components instance.
- `languageRegion`: A language region, typically created from a two-letter BCP 47 region subtag like `US`.

## See Also

### Creating a locale components instance

- [`init(identifier:)`](init(identifier_)~f2299b.md) — Creates a locale components instance with the specified identifier.
- [`init(locale:)`](init(locale_)~cee67c.md) — Creates a language components instance from an existing locale.
