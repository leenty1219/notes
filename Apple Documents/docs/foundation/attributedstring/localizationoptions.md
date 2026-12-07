---
title: "AttributedString.LocalizationOptions"
path: /documentation/foundation/attributedstring/localizationoptions
url: https://developer.apple.com/documentation/foundation/attributedstring/localizationoptions
kind: struct
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AttributedString.LocalizationOptions

*Structure*

Configuration options for the localization of text.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct LocalizationOptions
```

## Topics

### Initializers

- [`init()`](localizationoptions/init().md)

### Instance Properties

- [`applyReplacementIndexAttribute`](localizationoptions/applyreplacementindexattribute.md)
- [`concepts`](localizationoptions/concepts.md) — The inflection concepts for achieving automatic grammar agreement during localization.
- [`inflect`](localizationoptions/inflect.md) — Whether attributes for automatic grammar agreement and formatting should be processed upon loading the string. Default value is `true`.
- [`replacements`](localizationoptions/replacements.md)

### Type Methods

- [`localizedPhraseConcept(_:)`](localizationoptions/localizedphraseconcept(__)~06dbb0.md)
- [`termsOfAddressConcept(_:)`](localizationoptions/termsofaddressconcept(__)~689bc5.md)
