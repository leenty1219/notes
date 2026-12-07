---
title: "AttributeScopes.FoundationAttributes.InflectionAlternativeAttribute"
path: /documentation/foundation/attributescopes/foundationattributes/inflectionalternativeattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/foundationattributes/inflectionalternativeattribute
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeScopes.FoundationAttributes.InflectionAlternativeAttribute

*Enumeration*

An attribute that provides an alternative inflection phrase when the system can’t achieve grammatical agreement.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen enum InflectionAlternativeAttribute
```

## Overview

Use the `inflectionAlternativeAttribute` to provide an alternative phrase for cases where the system can’t achieve unambiguous grammatical agreement.

For example, suppose you want to inflect the masculine form for *welcome* in Spanish, *bienvenido*, but the system doesn’t know the person’s preferred terms of address. Add an `inflectionAlternative` to your [`LocalizedStringResource`](../../localizedstringresource.md), setting the alternative word or phrase in single quotation marks. The system uses the alternative when it can’t determine proper grammatical agreement.

```swift
// Define the resource with an inflection alternative.
let resource = LocalizedStringResource("^[Bienvenido](inflect: true, inflectionAlternative: 'Te damos la bienvenida').")

// Use the inflection alternative when the system can't determine agreement.
let result = AttributedString(localized: resource)
// result == "Te damos la bienvenida."
```

## Relationships

### Conforms To

- [`AttributedStringKey`](../../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DecodableAttributedStringKey`](../../decodableattributedstringkey.md) — A protocol that defines how an attribute key decodes its value.
- [`EncodableAttributedStringKey`](../../encodableattributedstringkey.md) — A protocol that defines how an attribute key encodes its value.
- [`MarkdownDecodableAttributedStringKey`](../../markdowndecodableattributedstringkey.md) — A protocol that defines how an attribute key decodes a value that corresponds to Markdown syntax.
- [`ObjectiveCConvertibleAttributedStringKey`](../../objectivecconvertibleattributedstringkey.md) — A protocol that defines Objective-C interoperability with an attribute key’s value type.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using automatic grammar agreement attributes

- [`inflect`](inflect.md) — A scope for accessing an inflection rule attribute.
- [`AttributeScopes.FoundationAttributes.InflectionRuleAttribute`](inflectionruleattribute.md) — A type for using an inflection rule as an attribute.
- [`agreementArgument`](agreementargument.md) — A scope for accessing an agreement argument attribute.
- [`AttributeScopes.FoundationAttributes.AgreementArgumentAttribute`](agreementargumentattribute.md) — An attribute that represents grammatical agreement with an argument in a localized string.
- [`agreementConcept`](agreementconcept.md) — A scope for accessing an agreement concept attribute.
- [`AttributeScopes.FoundationAttributes.AgreementConceptAttribute`](agreementconceptattribute.md) — An attribute that represents grammatical agreement for objects that aren’t part of the inflected text.
- [`morphology`](morphology.md) — A scope for accessing a morphology attribute.
- [`AttributeScopes.FoundationAttributes.MorphologyAttribute`](morphologyattribute.md) — A type for using a morphology as an attribute.
- [`referentConcept`](referentconcept.md) — A scope for accessing a referent concept attribute.
- [`AttributeScopes.FoundationAttributes.ReferentConceptAttribute`](referentconceptattribute.md) — An attribute that specifies a grammatical agreement concept for substituting pronouns in localized text.
- [`inflectionAlternative`](inflectionalternative.md) — A scope for accessing an inflection alternative attribute.
