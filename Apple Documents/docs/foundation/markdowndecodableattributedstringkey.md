---
title: "MarkdownDecodableAttributedStringKey"
path: /documentation/foundation/markdowndecodableattributedstringkey
url: https://developer.apple.com/documentation/foundation/markdowndecodableattributedstringkey
kind: protocol
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# MarkdownDecodableAttributedStringKey

*Protocol*

A protocol that defines how an attribute key decodes a value that corresponds to Markdown syntax.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
protocol MarkdownDecodableAttributedStringKey : AttributedStringKey
```

## Overview

This protocol is separate from [`DecodableAttributedStringKey`](decodableattributedstringkey.md) to separate explicit attributes defined by the SDK from Markdown’s semantic styling attributes. You use these attributes with Apple’s extended syntax for markdown: `^[text](attribute: value)`.

Using this protocol allows your markup names to differ from the names of your attributes. For example, the automatic grammar agreement feature uses markup like `^[text to inflect](inflect: true)`. This feature defines an [`AttributeScopes.FoundationAttributes.InflectionRuleAttribute`](attributescopes/foundationattributes/inflectionruleattribute.md) that conforms to [`MarkdownDecodableAttributedStringKey`](markdowndecodableattributedstringkey.md). The value of its `AttributeScopes/FoundationAttributes/InflectionRuleAttribute/name` proprerty is `NSInflect`, while its `AttributeScopes/FoundationAttributes/InflectionRuleAttribute/markdownName-aom1`, used in actual Markdown strings like the one shown here, is `inflect`.

To define your own attributes for use with Markdown syntax, make sure your attributes conform to this protocol. The markdown parser ignores attributes that don’t conform, even if you use the extended Markdown syntax.

> **Tip**
>
>  When creating attributed strings from Markdown-based initializers like [`init(markdown:options:baseURL:)`](attributedstring/init(markdown_options_baseurl_)-52n3u~89b4a7.md), be sure to set the [`allowsExtendedAttributes`](attributedstring/markdownparsingoptions/allowsextendedattributes.md) option. If you don’t include this option, the string won’t parse [`MarkdownDecodableAttributedStringKey`](markdowndecodableattributedstringkey.md)-based attributes.

## Topics

### Decoding Values

- [`decodeMarkdown(from:)`](markdowndecodableattributedstringkey/decodemarkdown(from_)~6d0b3f.md) — Decodes a value from the provided decoder.

### Accessing the Markdown Name

- [`markdownName`](markdowndecodableattributedstringkey/markdownname.md) — The Markdown name associated with an attributed string key.

## Relationships

### Inherits From

- [`AttributedStringKey`](attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`AttributeScopes.AccessibilityAttributes.AdjustedPitchAttribute`](attributescopes/accessibilityattributes/adjustedpitchattribute.md) — An attribute to adjust the pitch the spoken speech.
- [`AttributeScopes.AccessibilityAttributes.AnnouncementPriorityAttribute`](attributescopes/accessibilityattributes/announcementpriorityattribute.md) — An attribute to define the urgency of the announcement.
- [`AttributeScopes.AccessibilityAttributes.HeadingLevelAttribute`](attributescopes/accessibilityattributes/headinglevelattribute.md) — An attribute for the level of this heading.
- [`AttributeScopes.AccessibilityAttributes.IPANotationAttribute`](attributescopes/accessibilityattributes/ipanotationattribute.md) — An attribute to define the International Phonetic Alphabet representation for speech.
- [`AttributeScopes.AccessibilityAttributes.IncludesPunctuationAttribute`](attributescopes/accessibilityattributes/includespunctuationattribute.md) — An attribute to define how punctuation should be spoken.
- [`AttributeScopes.AccessibilityAttributes.QueueAnnouncementAttribute`](attributescopes/accessibilityattributes/queueannouncementattribute.md) — An attribute to define if speech announcements spoken by VoiceOver should be queued behind existing speech rather than interrupting speech in progress. *(deprecated)*
- [`AttributeScopes.AccessibilityAttributes.SpeechSSMLAttribute`](attributescopes/accessibilityattributes/speechssmlattribute.md) — An attribute for an SSML fragment describing how the annotated range should be spoken.
- [`AttributeScopes.AccessibilityAttributes.SpellOutAttribute`](attributescopes/accessibilityattributes/spelloutattribute.md) — An attribute to define if each character should be spoken separately.
- [`AttributeScopes.AccessibilityAttributes.TextCustomAttribute`](attributescopes/accessibilityattributes/textcustomattribute.md) — An attribute for custom, localized text attributes.
- [`AttributeScopes.AccessibilityAttributes.TextualContextAttribute`](attributescopes/accessibilityattributes/textualcontextattribute.md) — An attribute for the textual context.
- [`AttributeScopes.FoundationAttributes.AgreementArgumentAttribute`](attributescopes/foundationattributes/agreementargumentattribute.md) — An attribute that represents grammatical agreement with an argument in a localized string.
- [`AttributeScopes.FoundationAttributes.AgreementConceptAttribute`](attributescopes/foundationattributes/agreementconceptattribute.md) — An attribute that represents grammatical agreement for objects that aren’t part of the inflected text.
- [`AttributeScopes.FoundationAttributes.InflectionAlternativeAttribute`](attributescopes/foundationattributes/inflectionalternativeattribute.md) — An attribute that provides an alternative inflection phrase when the system can’t achieve grammatical agreement.
- [`AttributeScopes.FoundationAttributes.InflectionRuleAttribute`](attributescopes/foundationattributes/inflectionruleattribute.md) — A type for using an inflection rule as an attribute.
- [`AttributeScopes.FoundationAttributes.LanguageIdentifierAttribute`](attributescopes/foundationattributes/languageidentifierattribute.md) — A type for using a language identifier as an attribute.
- [`AttributeScopes.FoundationAttributes.LocalizedNumberFormatAttribute`](attributescopes/foundationattributes/localizednumberformatattribute.md)
- [`AttributeScopes.FoundationAttributes.MorphologyAttribute`](attributescopes/foundationattributes/morphologyattribute.md) — A type for using a morphology as an attribute.
- [`AttributeScopes.FoundationAttributes.ReferentConceptAttribute`](attributescopes/foundationattributes/referentconceptattribute.md) — An attribute that specifies a grammatical agreement concept for substituting pronouns in localized text.
