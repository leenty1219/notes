---
title: "NSInflectionRuleExplicit"
path: /documentation/foundation/nsinflectionruleexplicit
url: https://developer.apple.com/documentation/foundation/nsinflectionruleexplicit
kind: class
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# NSInflectionRuleExplicit

*Class*

An inflection rule that uses a morphology instance to determine how to inflect attribued strings.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```occ
@interface NSInflectionRuleExplicit : NSInflectionRule
```

## Topics

### Creating an Explicit Inflection Rule

- [`initWithMorphology:`](nsinflectionruleexplicit/initwithmorphology_~bb6371.md) — Creates an inflection rule with the given morphology.
- [`NSMorphology`](nsmorphology.md) — A description of the grammatical properties of a string.

### Accessing Rule Properties

- [`morphology`](nsinflectionruleexplicit/morphology.md) — The morphology used by this inflection rule.

## Relationships

### Inherits From

- [`NSInflectionRule`](nsinflectionrule.md) — A rule that affects how an attributed string performs automatic grammatical agreement.

## See Also

### Automatic grammar agreement

- [`NSInflectionRule`](nsinflectionrule.md) — A rule that affects how an attributed string performs automatic grammatical agreement.
- [`NSMorphology`](nsmorphology.md) — A description of the grammatical properties of a string.
- [`NSTermOfAddress`](nstermofaddress.md) — The type for representing grammatical gender in localized text.
- [`NSMorphologyPronoun`](nsmorphologypronoun.md) — A custom pronoun for referring to a third person.
