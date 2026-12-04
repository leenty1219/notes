---
title: "InflectionConcept"
path: /documentation/foundation/inflectionconcept
url: https://developer.apple.com/documentation/foundation/inflectionconcept
kind: enum
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# InflectionConcept

*Enumeration*

An inflection method to use when localizing text.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
enum InflectionConcept
```

## Overview

Use `InflectionConcept` when you want to make a localizable string grammatically agree with a phrase or term of address that isn’t part of the text you’re localizing. Set [`InflectionConcept`](inflectionconcept.md) on the [`concepts`](attributedstring/localizationoptions/concepts.md) property of [`AttributedString.LocalizationOptions`](attributedstring/localizationoptions.md) to specify the inflection concepts to use while inflecting text.

For examples of how to use inflection concepts, see:

- [`AttributeScopes.FoundationAttributes.ReferentConceptAttribute`](attributescopes/foundationattributes/referentconceptattribute.md)
- [`AttributeScopes.FoundationAttributes.AgreementConceptAttribute`](attributescopes/foundationattributes/agreementconceptattribute.md)

## Topics

### Using inflection concepts

- [`InflectionConcept.termsOfAddress(_:)`](inflectionconcept/termsofaddress(__)~a09530.md) — Indicates that the system uses the associated terms of address for grammatical agreement when localizing text.
- [`InflectionConcept.localizedPhrase(_:)`](inflectionconcept/localizedphrase(__)~e3792d.md) — Indicates that the system uses the associated string for grammatical agreement when localizing text.

## Relationships

### Conforms To

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Automatic grammar agreement

- [`InflectionRule`](inflectionrule.md) — A rule that affects how an attributed string performs automatic grammatical agreement.
- [`Morphology`](morphology.md) — A description of the grammatical properties of a string.
- [`TermOfAddress`](termofaddress.md) — The type for representing grammatical gender in localized text.
- [`Morphology.Pronoun`](morphology/pronoun.md) — A custom pronoun for referring to a third person.
