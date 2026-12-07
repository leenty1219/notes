---
title: "Morphology.Pronoun"
path: /documentation/foundation/morphology/pronoun
url: https://developer.apple.com/documentation/foundation/morphology/pronoun
kind: struct
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# Morphology.Pronoun

*Structure*

A custom pronoun for referring to a third person.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct Pronoun
```

## Overview

Create instances of [`Morphology.Pronoun`](pronoun.md) when you need to define custom pronouns for a localized term of address.

For examples of how to create custom pronouns, see [`TermOfAddress`](../termofaddress.md).

## Topics

### Creating pronouns

- [`init(pronoun:morphology:dependentMorphology:)`](pronoun/init(pronoun_morphology_dependentmorphology_)~8eff8f.md) — Creates a pronoun with the specified name, morphology, and dependent morphology.

### Using pronouns

- [`pronoun`](pronoun/pronoun.md) — The string representation of the pronoun.
- [`morphology`](pronoun/morphology.md) — The morphology of the pronoun form.
- [`dependentMorphology`](pronoun/dependentmorphology.md) — The dependent morphology of the pronoun form.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Automatic grammar agreement

- [`InflectionRule`](../inflectionrule.md) — A rule that affects how an attributed string performs automatic grammatical agreement.
- [`Morphology`](../morphology.md) — A description of the grammatical properties of a string.
- [`TermOfAddress`](../termofaddress.md) — The type for representing grammatical gender in localized text.
- [`InflectionConcept`](../inflectionconcept.md) — An inflection method to use when localizing text.
