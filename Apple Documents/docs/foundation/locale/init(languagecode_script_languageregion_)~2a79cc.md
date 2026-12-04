---
title: "init(languageCode:script:languageRegion:)"
path: /documentation/foundation/locale/init(languagecode:script:languageregion:)
url: https://developer.apple.com/documentation/foundation/locale/init(languagecode:script:languageregion:)
kind: init
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(languageCode:script:languageRegion:)

*Initializer*

Creates a locale with the specified language code, script, and region identifier.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(languageCode: Locale.LanguageCode? = nil, script: Locale.Script? = nil, languageRegion: Locale.Region? = nil)
```

## Parameters

- `languageCode`: A language code, typically created from a two- or three-letter language code specified by ISO 639.
- `script`: The script to use for the new locale components instance.
- `languageRegion`: A language region, typically created from a two-letter BCP 47 region subtag like `US`.

## See Also

### Creating a locale by components

- [`init(components:)`](init(components_)~16439c.md) — Creates a locale from the given components.
- [`Locale.Components`](components.md) — A type that represents the components of a locale, for use when creating a locale with specific overrides.
- [`init(languageComponents:)`](init(languagecomponents_)~bd37c1.md) — Creates a locale from the given language components.
- [`Locale.Language.Components`](language-swift.struct/components.md) — A type that identifies a language by its various components.
