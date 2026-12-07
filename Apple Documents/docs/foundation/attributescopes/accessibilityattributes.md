---
title: "AttributeScopes.AccessibilityAttributes"
path: /documentation/foundation/attributescopes/accessibilityattributes
url: https://developer.apple.com/documentation/foundation/attributescopes/accessibilityattributes
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeScopes.AccessibilityAttributes

*Structure*

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct AccessibilityAttributes
```

## Topics

### Instance Properties

- [`accessibilityHeadingLevel`](accessibilityattributes/accessibilityheadinglevel.md)
- [`accessibilitySpeechAdjustedPitch`](accessibilityattributes/accessibilityspeechadjustedpitch.md)
- [`accessibilitySpeechAnnouncementPriority`](accessibilityattributes/accessibilityspeechannouncementpriority.md)
- [`accessibilitySpeechAnnouncementsQueued`](accessibilityattributes/accessibilityspeechannouncementsqueued.md) *(deprecated)*
- [`accessibilitySpeechIncludesPunctuation`](accessibilityattributes/accessibilityspeechincludespunctuation.md)
- [`accessibilitySpeechPhoneticNotation`](accessibilityattributes/accessibilityspeechphoneticnotation.md)
- [`accessibilitySpeechSSML`](accessibilityattributes/accessibilityspeechssml.md) — An SSML fragment describing how the annotated range should be spoken.
- [`accessibilitySpeechSpellsOutCharacters`](accessibilityattributes/accessibilityspeechspellsoutcharacters.md)
- [`accessibilityTextCustom`](accessibilityattributes/accessibilitytextcustom.md)
- [`accessibilityTextualContext`](accessibilityattributes/accessibilitytextualcontext.md)

### Enumerations

- [`AttributeScopes.AccessibilityAttributes.AdjustedPitchAttribute`](accessibilityattributes/adjustedpitchattribute.md) — An attribute to adjust the pitch the spoken speech.
- [`AttributeScopes.AccessibilityAttributes.AnnouncementPriorityAttribute`](accessibilityattributes/announcementpriorityattribute.md) — An attribute to define the urgency of the announcement.
- [`AttributeScopes.AccessibilityAttributes.HeadingLevelAttribute`](accessibilityattributes/headinglevelattribute.md) — An attribute for the level of this heading.
- [`AttributeScopes.AccessibilityAttributes.IPANotationAttribute`](accessibilityattributes/ipanotationattribute.md) — An attribute to define the International Phonetic Alphabet representation for speech.
- [`AttributeScopes.AccessibilityAttributes.IncludesPunctuationAttribute`](accessibilityattributes/includespunctuationattribute.md) — An attribute to define how punctuation should be spoken.
- [`AttributeScopes.AccessibilityAttributes.QueueAnnouncementAttribute`](accessibilityattributes/queueannouncementattribute.md) — An attribute to define if speech announcements spoken by VoiceOver should be queued behind existing speech rather than interrupting speech in progress. *(deprecated)*
- [`AttributeScopes.AccessibilityAttributes.SpeechSSMLAttribute`](accessibilityattributes/speechssmlattribute.md) — An attribute for an SSML fragment describing how the annotated range should be spoken.
- [`AttributeScopes.AccessibilityAttributes.SpellOutAttribute`](accessibilityattributes/spelloutattribute.md) — An attribute to define if each character should be spoken separately.
- [`AttributeScopes.AccessibilityAttributes.TextCustomAttribute`](accessibilityattributes/textcustomattribute.md) — An attribute for custom, localized text attributes.
- [`AttributeScopes.AccessibilityAttributes.TextualContextAttribute`](accessibilityattributes/textualcontextattribute.md) — An attribute for the textual context.

## Relationships

### Conforms To

- [`AttributeScope`](../attributescope.md) — A type that organizes attributes into a grouping, and supports dynamic member lookup and serialization of attribute keys.
- [`DecodingConfigurationProviding`](../decodingconfigurationproviding.md) — A protocol whose conformers provide a configuration instance to help decode types that don’t support encoding by themselves.
- [`EncodingConfigurationProviding`](../encodingconfigurationproviding.md) — A protocol whose conformers provide a configuration instance to help encode types that don’t support encoding by themselves.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
