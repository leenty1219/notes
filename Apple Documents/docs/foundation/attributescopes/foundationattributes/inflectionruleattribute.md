---
title: "AttributeScopes.FoundationAttributes.InflectionRuleAttribute"
path: /documentation/foundation/attributescopes/foundationattributes/inflectionruleattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/foundationattributes/inflectionruleattribute
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeScopes.FoundationAttributes.InflectionRuleAttribute

*Enumeration*

A type for using an inflection rule as an attribute.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen enum InflectionRuleAttribute
```

## Relationships

### Conforms To

- [`AttributedStringKey`](../../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DecodableAttributedStringKey`](../../decodableattributedstringkey.md) — A protocol that defines how an attribute key decodes its value.
- [`EncodableAttributedStringKey`](../../encodableattributedstringkey.md) — A protocol that defines how an attribute key encodes its value.
- [`MarkdownDecodableAttributedStringKey`](../../markdowndecodableattributedstringkey.md) — A protocol that defines how an attribute key decodes a value that corresponds to Markdown syntax.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using automatic grammar agreement attributes

- [`inflect`](inflect.md) — A scope for accessing an inflection rule attribute.
- [`agreementArgument`](agreementargument.md) — A scope for accessing an agreement argument attribute.
- [`AttributeScopes.FoundationAttributes.AgreementArgumentAttribute`](agreementargumentattribute.md) — An attribute that represents grammatical agreement with an argument in a localized string.
- [`agreementConcept`](agreementconcept.md) — A scope for accessing an agreement concept attribute.
- [`AttributeScopes.FoundationAttributes.AgreementConceptAttribute`](agreementconceptattribute.md) — An attribute that represents grammatical agreement for objects that aren’t part of the inflected text.
- [`morphology`](morphology.md) — A scope for accessing a morphology attribute.
- [`AttributeScopes.FoundationAttributes.MorphologyAttribute`](morphologyattribute.md) — A type for using a morphology as an attribute.
- [`referentConcept`](referentconcept.md) — A scope for accessing a referent concept attribute.
- [`AttributeScopes.FoundationAttributes.ReferentConceptAttribute`](referentconceptattribute.md) — An attribute that specifies a grammatical agreement concept for substituting pronouns in localized text.
- [`inflectionAlternative`](inflectionalternative.md) — A scope for accessing an inflection alternative attribute.
- [`AttributeScopes.FoundationAttributes.InflectionAlternativeAttribute`](inflectionalternativeattribute.md) — An attribute that provides an alternative inflection phrase when the system can’t achieve grammatical agreement.
