---
title: "init(languageComponents:)"
path: /documentation/foundation/locale/init(languagecomponents:)
url: https://developer.apple.com/documentation/foundation/locale/init(languagecomponents:)
kind: init
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(languageComponents:)

*Initializer*

Creates a locale from the given language components.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(languageComponents: Locale.Language.Components)
```

## Parameters

- `languageComponents`: A [`Locale.Language.Components`](language-swift.struct/components.md) instance that provides language components that identify a locale.

## See Also

### Creating a locale by components

- [`init(components:)`](init(components_)~16439c.md) — Creates a locale from the given components.
- [`Locale.Components`](components.md) — A type that represents the components of a locale, for use when creating a locale with specific overrides.
- [`init(languageCode:script:languageRegion:)`](init(languagecode_script_languageregion_)~2a79cc.md) — Creates a locale with the specified language code, script, and region identifier.
- [`Locale.Language.Components`](language-swift.struct/components.md) — A type that identifies a language by its various components.
