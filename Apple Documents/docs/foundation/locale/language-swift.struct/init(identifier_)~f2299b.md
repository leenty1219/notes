---
title: "init(identifier:)"
path: /documentation/foundation/locale/language-swift.struct/init(identifier:)
url: https://developer.apple.com/documentation/foundation/locale/language-swift.struct/init(identifier:)
kind: init
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(identifier:)

*Initializer*

Creates a language from an identifier.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(identifier: String)
```

## Parameters

- `identifier`: A Unicode language identifier, like `en-US`, `es-419`, or `zh-Hant-TW`.

## See Also

### Creating a language

- [`init(components:)`](init(components_)~16439c.md) — Creates a language from its component values.
- [`Locale.Language.Components`](components.md) — A type that identifies a language by its various components.
- [`init(languageCode:script:region:)`](init(languagecode_script_region_)~ed1983.md) — Creates a language from a given language code, script, and region.
