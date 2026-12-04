---
title: "inflectionRule"
path: /documentation/foundation/nsattributedstring/key/inflectionrule
url: https://developer.apple.com/documentation/foundation/nsattributedstring/key/inflectionrule
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# inflectionRule

*Type Property*

An attribute that tells the system how to apply grammar rules and other modifiers to the range of text.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static let inflectionRule: NSAttributedString.Key
```

## Discussion

The value of this key is an [`NSInflectionRule`](../../nsinflectionrule.md) object.

## See Also

### Getting translation-related attribute keys

- [`languageIdentifier`](languageidentifier.md) — The language identifier associated with the range of text.
- [`morphology`](morphology.md) — An attribute that contains grammatical properties to apply to the text.
- [`inflectionAlternative`](inflectionalternative.md) — The alternative translation for a string when no suitable inflection exists.
- [`agreeWithArgument`](agreewithargument.md) — An attribute key whose value indicates inflection agreement with a specific argument.
- [`agreeWithConcept`](agreewithconcept.md) — An attribute key whose value indicates inflection agreement with a specific concept.
- [`referentConcept`](referentconcept.md) — An attribute key whose value indicates the referent concept for inflection.
- [`localizedNumberFormat`](localizednumberformat.md) — An attribute key whose value specifies a localized number format.
