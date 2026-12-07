---
title: "Locale.Language.Components"
path: /documentation/foundation/locale/language-swift.struct/components
url: https://developer.apple.com/documentation/foundation/locale/language-swift.struct/components
kind: struct
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# Locale.Language.Components

*Structure*

A type that identifies a language by its various components.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct Components
```

## Topics

### Creating a language components instance

- [`init(identifier:)`](components/init(identifier_)~f2299b.md) — Creates a language components instance from a language identifier.
- [`init(language:)`](components/init(language_)~0e30ba.md) — Creates a language components instance from an existing language instance.
- [`init(languageCode:script:region:)`](components/init(languagecode_script_region_)~ed1983.md) — Creates a language components instance from a given language code, script, and region.

### Examining language component properties

- [`languageCode`](components/languagecode.md) — The language code that identifies this language.
- [`Locale.LanguageCode`](../languagecode-swift.struct.md) — An alphabetical code associated with a language.
- [`region`](components/region.md) — The region used with this language.
- [`Locale.Region`](../region-swift.struct.md) — A type that represents a geographic region, for use in specifying a locale or language.
- [`script`](components/script.md) — The written script used by this language.
- [`Locale.Script`](../script.md) — The written script used with a given language.

## Relationships

### Conforms To

- [`Decodable`](../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a locale by components

- [`init(components:)`](../init(components_)~16439c.md) — Creates a locale from the given components.
- [`Locale.Components`](../components.md) — A type that represents the components of a locale, for use when creating a locale with specific overrides.
- [`init(languageCode:script:languageRegion:)`](../init(languagecode_script_languageregion_)~2a79cc.md) — Creates a locale with the specified language code, script, and region identifier.
- [`init(languageComponents:)`](../init(languagecomponents_)~bd37c1.md) — Creates a locale from the given language components.
