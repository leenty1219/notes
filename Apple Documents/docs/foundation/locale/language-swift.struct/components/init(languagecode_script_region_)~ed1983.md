---
title: "init(languageCode:script:region:)"
path: /documentation/foundation/locale/language-swift.struct/components/init(languagecode:script:region:)
url: https://developer.apple.com/documentation/foundation/locale/language-swift.struct/components/init(languagecode:script:region:)
kind: init
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(languageCode:script:region:)

*Initializer*

Creates a language components instance from a given language code, script, and region.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(languageCode: Locale.LanguageCode? = nil, script: Locale.Script? = nil, region: Locale.Region? = nil)
```

## Parameters

- `languageCode`: The language code to use for the new components instance.
- `script`: The script to use for the new components instance.
- `region`: The region to use for the new components instance.

## See Also

### Creating a language components instance

- [`init(identifier:)`](init(identifier_)~f2299b.md) — Creates a language components instance from a language identifier.
- [`init(language:)`](init(language_)~0e30ba.md) — Creates a language components instance from an existing language instance.
