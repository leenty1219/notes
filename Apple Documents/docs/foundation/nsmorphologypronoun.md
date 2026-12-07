---
title: "NSMorphologyPronoun"
path: /documentation/foundation/nsmorphologypronoun
url: https://developer.apple.com/documentation/foundation/nsmorphologypronoun
kind: class
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# NSMorphologyPronoun

*Class*

A custom pronoun for referring to a third person.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@interface NSMorphologyPronoun : NSObject
```

## Overview

Create instances of [`NSMorphologyPronoun`](nsmorphologypronoun.md) when you need to define custom pronouns for a localized term of address.

For examples of how to create custom pronouns, see [`TermOfAddress`](termofaddress.md).

## Topics

### Using pronouns

- [`pronoun`](nsmorphologypronoun/pronoun.md)
- [`morphology`](nsmorphologypronoun/morphology.md)
- [`dependentMorphology`](nsmorphologypronoun/dependentmorphology.md)

### Instance Methods

- [`initWithPronoun:morphology:dependentMorphology:`](nsmorphologypronoun/initwithpronoun_morphology_dependentmorphology_~58f37c.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Automatic grammar agreement

- [`NSInflectionRule`](nsinflectionrule.md) — A rule that affects how an attributed string performs automatic grammatical agreement.
- [`NSInflectionRuleExplicit`](nsinflectionruleexplicit.md) — An inflection rule that uses a morphology instance to determine how to inflect attribued strings.
- [`NSMorphology`](nsmorphology.md) — A description of the grammatical properties of a string.
- [`NSTermOfAddress`](nstermofaddress.md) — The type for representing grammatical gender in localized text.
