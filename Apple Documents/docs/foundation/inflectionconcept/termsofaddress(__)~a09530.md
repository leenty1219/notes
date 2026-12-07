---
title: "InflectionConcept.termsOfAddress(_:)"
path: /documentation/foundation/inflectionconcept/termsofaddress(_:)
url: https://developer.apple.com/documentation/foundation/inflectionconcept/termsofaddress(_:)
kind: case
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# InflectionConcept.termsOfAddress(_:)

*Case*

Indicates that the system uses the associated terms of address for grammatical agreement when localizing text.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
case termsOfAddress([TermOfAddress])
```

## Parameters

- `[TermOfAddress]`: A list of preferred terms of address for localizing text.

## Discussion

When inflecting text the first term of address which can be used in the target language is the one used for pronoun substitution and grammar agreement.

## See Also

### Using inflection concepts

- [`InflectionConcept.localizedPhrase(_:)`](localizedphrase(__)~e3792d.md) — Indicates that the system uses the associated string for grammatical agreement when localizing text.
