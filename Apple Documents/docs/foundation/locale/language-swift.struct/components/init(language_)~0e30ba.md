---
title: "init(language:)"
path: /documentation/foundation/locale/language-swift.struct/components/init(language:)
url: https://developer.apple.com/documentation/foundation/locale/language-swift.struct/components/init(language:)
kind: init
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(language:)

*Initializer*

Creates a language components instance from an existing language instance.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(language: Locale.Language)
```

## Parameters

- `language`: A [`Locale.Language`](../../language-swift.struct.md) instance. This initializer copies over the language code, script, and region from the provided language.

## See Also

### Creating a language components instance

- [`init(identifier:)`](init(identifier_)~f2299b.md) — Creates a language components instance from a language identifier.
- [`init(languageCode:script:region:)`](init(languagecode_script_region_)~ed1983.md) — Creates a language components instance from a given language code, script, and region.
