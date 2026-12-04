---
title: "AttributedStringKey"
path: /documentation/foundation/attributedstringkey
url: https://developer.apple.com/documentation/foundation/attributedstringkey
kind: protocol
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributedStringKey

*Protocol*

A type that defines an attribute’s name and type.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
protocol AttributedStringKey : SendableMetatype
```

## Overview

You don’t instantiate types that conform to this protocol. Rather, dynamic member lookup uses this type as the basis for looking up key paths on [`AttributedString`](attributedstring.md) subtypes when using an [`AttributeScope`](attributescope.md) type parameter. When it also conforms to [`CodableAttributedStringKey`](codableattributedstringkey.md), (or [`DecodableAttributedStringKey`](decodableattributedstringkey.md)/[`EncodableAttributedStringKey`](encodableattributedstringkey.md) if the type isn’t fully codable), the [`AttributedStringKey`](attributedstringkey.md) describes which attributes of an [`AttributedString`](attributedstring.md) support encoding or decoding.

Attribute owners — typically frameworks — declare a key like the following:

```swift
enum OutlineColorAttribute : AttributedStringKey {
    typealias Value = Color
    static let name = "OutlineColor"
}
```

Callers can use these types to get attribute values from attributed strings, but typically you want to reference them by name. Attribute owners enable this by creating one or more structures that conform to [`AttributeScope`](attributescope.md), in which they provide short names for their attributes that map to the [`AttributedStringKey`](attributedstringkey.md) type. The following example shows how to do this:

```swift
struct MyTextStyleAttributes : AttributeScope {
    let outlineColor : OutlineColorAttribute // OutlineColorAttribute.Value == Color
    let shadowColor : ShadowColorAttribute // ShadowColorAttribute.Value == Color
    // etc.
}
```

After you extend [`AttributeScope`](attributescope.md) like this, extend [`AttributeDynamicLookup`](attributedynamiclookup.md) to allow callers to use dynamic member lookup syntax, like `myAttributedString.outlineColor = .red`.

## Topics

### Delcaring Key Properties

- [`name`](attributedstringkey/name.md) — The name of the key.
- [`Value`](attributedstringkey/value.md) — The type of the key’s value.

### Describing the Key

- [`description`](attributedstringkey/description.md)

### Type Properties

- [`inheritedByAddedText`](attributedstringkey/inheritedbyaddedtext.md)
- [`invalidationConditions`](attributedstringkey/invalidationconditions.md)
- [`runBoundaries`](attributedstringkey/runboundaries.md)

## Relationships

### Inherits From

- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`DecodableAttributedStringKey`](decodableattributedstringkey.md) — A protocol that defines how an attribute key decodes its value.
- [`EncodableAttributedStringKey`](encodableattributedstringkey.md) — A protocol that defines how an attribute key encodes its value.
- [`MarkdownDecodableAttributedStringKey`](markdowndecodableattributedstringkey.md) — A protocol that defines how an attribute key decodes a value that corresponds to Markdown syntax.
- [`ObjectiveCConvertibleAttributedStringKey`](objectivecconvertibleattributedstringkey.md) — A protocol that defines Objective-C interoperability with an attribute key’s value type.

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
- [`AttributeScopes.AppKitAttributes.AdaptiveImageGlyphAttribute`](attributescopes/appkitattributes/adaptiveimageglyphattribute.md)
- [`AttributeScopes.AppKitAttributes.AttachmentAttribute`](attributescopes/appkitattributes/attachmentattribute.md)
- [`AttributeScopes.AppKitAttributes.BackgroundColorAttribute`](attributescopes/appkitattributes/backgroundcolorattribute.md)
- [`AttributeScopes.AppKitAttributes.BaselineOffsetAttribute`](attributescopes/appkitattributes/baselineoffsetattribute.md)
- [`AttributeScopes.AppKitAttributes.CursorAttribute`](attributescopes/appkitattributes/cursorattribute.md)
- [`AttributeScopes.AppKitAttributes.ExpansionAttribute`](attributescopes/appkitattributes/expansionattribute.md) *(deprecated)*
- [`AttributeScopes.AppKitAttributes.FontAttribute`](attributescopes/appkitattributes/fontattribute.md)
- [`AttributeScopes.AppKitAttributes.ForegroundColorAttribute`](attributescopes/appkitattributes/foregroundcolorattribute.md)
- [`AttributeScopes.AppKitAttributes.GlyphInfoAttribute`](attributescopes/appkitattributes/glyphinfoattribute.md)
- [`AttributeScopes.AppKitAttributes.KernAttribute`](attributescopes/appkitattributes/kernattribute.md)
- [`AttributeScopes.AppKitAttributes.LigatureAttribute`](attributescopes/appkitattributes/ligatureattribute.md)
- [`AttributeScopes.AppKitAttributes.MarkedClauseSegmentAttribute`](attributescopes/appkitattributes/markedclausesegmentattribute.md)
- [`AttributeScopes.AppKitAttributes.ObliquenessAttribute`](attributescopes/appkitattributes/obliquenessattribute.md) *(deprecated)*
- [`AttributeScopes.AppKitAttributes.ParagraphStyleAttribute`](attributescopes/appkitattributes/paragraphstyleattribute.md)
- [`AttributeScopes.AppKitAttributes.ShadowAttribute`](attributescopes/appkitattributes/shadowattribute.md)
- [`AttributeScopes.AppKitAttributes.StrikethroughColorAttribute`](attributescopes/appkitattributes/strikethroughcolorattribute.md)
- [`AttributeScopes.AppKitAttributes.StrikethroughStyleAttribute`](attributescopes/appkitattributes/strikethroughstyleattribute.md)
- [`AttributeScopes.AppKitAttributes.StrokeColorAttribute`](attributescopes/appkitattributes/strokecolorattribute.md)
- [`AttributeScopes.AppKitAttributes.StrokeWidthAttribute`](attributescopes/appkitattributes/strokewidthattribute.md)
- [`AttributeScopes.AppKitAttributes.SuperscriptAttribute`](attributescopes/appkitattributes/superscriptattribute.md)
- [`AttributeScopes.AppKitAttributes.TextAlternativesAttribute`](attributescopes/appkitattributes/textalternativesattribute.md)
- [`AttributeScopes.AppKitAttributes.TextEffectAttribute`](attributescopes/appkitattributes/texteffectattribute.md)
- [`AttributeScopes.AppKitAttributes.ToolTipAttribute`](attributescopes/appkitattributes/tooltipattribute.md)
- [`AttributeScopes.AppKitAttributes.TrackingAttribute`](attributescopes/appkitattributes/trackingattribute.md)
- [`AttributeScopes.AppKitAttributes.UnderlineColorAttribute`](attributescopes/appkitattributes/underlinecolorattribute.md)
- [`AttributeScopes.AppKitAttributes.UnderlineStyleAttribute`](attributescopes/appkitattributes/underlinestyleattribute.md)
- [`AttributeScopes.CoreTextAttributes.LineHeightAttribute`](attributescopes/coretextattributes/lineheightattribute.md) — An attribute for defining the height of lines in a text.
- [`AttributeScopes.CoreTextAttributes.TextAlignmentAttribute`](attributescopes/coretextattributes/textalignmentattribute.md) — An attribute defining the explicit horizontal alignment of a paragraph.
- [`AttributeScopes.FoundationAttributes.AgreementArgumentAttribute`](attributescopes/foundationattributes/agreementargumentattribute.md) — An attribute that represents grammatical agreement with an argument in a localized string.
- [`AttributeScopes.FoundationAttributes.AgreementConceptAttribute`](attributescopes/foundationattributes/agreementconceptattribute.md) — An attribute that represents grammatical agreement for objects that aren’t part of the inflected text.
- [`AttributeScopes.FoundationAttributes.AlternateDescriptionAttribute`](attributescopes/foundationattributes/alternatedescriptionattribute.md) — A type for using an alternative description as an attribute.
- [`AttributeScopes.FoundationAttributes.ByteCountAttribute`](attributescopes/foundationattributes/bytecountattribute.md)
- [`AttributeScopes.FoundationAttributes.DateFieldAttribute`](attributescopes/foundationattributes/datefieldattribute.md) — A type for using a date field as an attribute.
- [`AttributeScopes.FoundationAttributes.DurationFieldAttribute`](attributescopes/foundationattributes/durationfieldattribute.md)
- [`AttributeScopes.FoundationAttributes.ImageURLAttribute`](attributescopes/foundationattributes/imageurlattribute.md) — A type for using an image URL as an attribute.
- [`AttributeScopes.FoundationAttributes.InflectionAlternativeAttribute`](attributescopes/foundationattributes/inflectionalternativeattribute.md) — An attribute that provides an alternative inflection phrase when the system can’t achieve grammatical agreement.
- [`AttributeScopes.FoundationAttributes.InflectionRuleAttribute`](attributescopes/foundationattributes/inflectionruleattribute.md) — A type for using an inflection rule as an attribute.
- [`AttributeScopes.FoundationAttributes.InlinePresentationIntentAttribute`](attributescopes/foundationattributes/inlinepresentationintentattribute.md) — A type for using an inline presentation intent as an attribute.
- [`AttributeScopes.FoundationAttributes.LanguageIdentifierAttribute`](attributescopes/foundationattributes/languageidentifierattribute.md) — A type for using a language identifier as an attribute.
- [`AttributeScopes.FoundationAttributes.LinkAttribute`](attributescopes/foundationattributes/linkattribute.md) — A type for using a link as an attribute.
- [`AttributeScopes.FoundationAttributes.ListItemDelimiterAttribute`](attributescopes/foundationattributes/listitemdelimiterattribute.md)
- [`AttributeScopes.FoundationAttributes.LocalizedNumberFormatAttribute`](attributescopes/foundationattributes/localizednumberformatattribute.md)
- [`AttributeScopes.FoundationAttributes.LocalizedStringArgumentAttributes.LocalizedDateArgumentAttribute`](attributescopes/foundationattributes/localizedstringargumentattributes-swift.struct/localizeddateargumentattribute.md) — A type for a date argument used to format the run with this attribute.
- [`AttributeScopes.FoundationAttributes.LocalizedStringArgumentAttributes.LocalizedDateIntervalArgumentAttribute`](attributescopes/foundationattributes/localizedstringargumentattributes-swift.struct/localizeddateintervalargumentattribute.md) — A type for a date interval argument used to format the run with this attribute.
- [`AttributeScopes.FoundationAttributes.LocalizedStringArgumentAttributes.LocalizedNumericArgumentAttribute`](attributescopes/foundationattributes/localizedstringargumentattributes-swift.struct/localizednumericargumentattribute.md) — A type for a numeric argument used to format the run with this attribute.
- [`AttributeScopes.FoundationAttributes.LocalizedStringArgumentAttributes.LocalizedURLArgumentAttribute`](attributescopes/foundationattributes/localizedstringargumentattributes-swift.struct/localizedurlargumentattribute.md) — A type for a URL argument used to format the run with this attribute.
- [`AttributeScopes.FoundationAttributes.MarkdownSourcePositionAttribute`](attributescopes/foundationattributes/markdownsourcepositionattribute.md) — A type for using a markdown source position as an attribute.
- [`AttributeScopes.FoundationAttributes.MeasurementAttribute`](attributescopes/foundationattributes/measurementattribute.md)
- [`AttributeScopes.FoundationAttributes.MorphologyAttribute`](attributescopes/foundationattributes/morphologyattribute.md) — A type for using a morphology as an attribute.
- [`AttributeScopes.FoundationAttributes.NumberFormatAttributes.NumberPartAttribute`](attributescopes/foundationattributes/numberformatattributes/numberpartattribute.md)
- [`AttributeScopes.FoundationAttributes.NumberFormatAttributes.SymbolAttribute`](attributescopes/foundationattributes/numberformatattributes/symbolattribute.md)
- [`AttributeScopes.FoundationAttributes.PersonNameComponentAttribute`](attributescopes/foundationattributes/personnamecomponentattribute.md) — A type for using a person name component as an attribute.
- [`AttributeScopes.FoundationAttributes.PresentationIntentAttribute`](attributescopes/foundationattributes/presentationintentattribute.md) — A type for using a presentation intent as an attribute.
- [`AttributeScopes.FoundationAttributes.ReferentConceptAttribute`](attributescopes/foundationattributes/referentconceptattribute.md) — An attribute that specifies a grammatical agreement concept for substituting pronouns in localized text.
- [`AttributeScopes.FoundationAttributes.ReplacementIndexAttribute`](attributescopes/foundationattributes/replacementindexattribute.md) — A type for using a replacement index as an attribute.
- [`AttributeScopes.FoundationAttributes.WritingDirectionAttribute`](attributescopes/foundationattributes/writingdirectionattribute.md) — The attribute key for the base writing direction of a paragraph.
- [`AttributeScopes.SpeechAttributes.ConfidenceAttribute`](attributescopes/speechattributes/confidenceattribute.md) — A confidence level (0–1) of the associated transcription text.
- [`AttributeScopes.SpeechAttributes.TimeRangeAttribute`](attributescopes/speechattributes/timerangeattribute.md) — The time range in the source audio corresponding to the associated transcription text.
- [`AttributeScopes.SwiftUIAttributes.AdaptiveImageGlyphAttribute`](attributescopes/swiftuiattributes/adaptiveimageglyphattribute.md) — A key for an adaptive image glyph inside a run of attributed text.
- [`AttributeScopes.SwiftUIAttributes.BackgroundColorAttribute`](attributescopes/swiftuiattributes/backgroundcolorattribute.md) — A key for the color that fills the area behind a run of attributed text.
- [`AttributeScopes.SwiftUIAttributes.BaselineOffsetAttribute`](attributescopes/swiftuiattributes/baselineoffsetattribute.md) — A key for the distance a run of attributed text shifts from its baseline.
- [`AttributeScopes.SwiftUIAttributes.FontAttribute`](attributescopes/swiftuiattributes/fontattribute.md) — A key for the font of a run of attributed text.
- [`AttributeScopes.SwiftUIAttributes.ForegroundColorAttribute`](attributescopes/swiftuiattributes/foregroundcolorattribute.md) — A key for the color that draws a run of attributed text.
- [`AttributeScopes.SwiftUIAttributes.KerningAttribute`](attributescopes/swiftuiattributes/kerningattribute.md) — A key for the space added between specific pairs of characters in a run of attributed text.
- [`AttributeScopes.SwiftUIAttributes.StrikethroughStyleAttribute`](attributescopes/swiftuiattributes/strikethroughstyleattribute.md) — A key for the line drawn through a run of attributed text.
- [`AttributeScopes.SwiftUIAttributes.TrackingAttribute`](attributescopes/swiftuiattributes/trackingattribute.md) — A key for the space added between every character of a run of attributed text.
- [`AttributeScopes.SwiftUIAttributes.UnderlineStyleAttribute`](attributescopes/swiftuiattributes/underlinestyleattribute.md) — A key for the line drawn under a run of attributed text.
- [`AttributeScopes.TranslationAttributes.SkipTranslationAttribute`](attributescopes/translationattributes/skiptranslationattribute.md) — The attribute key for skipping translation.
- [`AttributeScopes.UIKitAttributes.AdaptiveImageGlyphAttribute`](attributescopes/uikitattributes/adaptiveimageglyphattribute.md)
- [`AttributeScopes.UIKitAttributes.AttachmentAttribute`](attributescopes/uikitattributes/attachmentattribute.md)
- [`AttributeScopes.UIKitAttributes.BackgroundColorAttribute`](attributescopes/uikitattributes/backgroundcolorattribute.md)
- [`AttributeScopes.UIKitAttributes.BaselineOffsetAttribute`](attributescopes/uikitattributes/baselineoffsetattribute.md)
- [`AttributeScopes.UIKitAttributes.ExpansionAttribute`](attributescopes/uikitattributes/expansionattribute.md) *(deprecated)*
- [`AttributeScopes.UIKitAttributes.FontAttribute`](attributescopes/uikitattributes/fontattribute.md)
- [`AttributeScopes.UIKitAttributes.ForegroundColorAttribute`](attributescopes/uikitattributes/foregroundcolorattribute.md)
- [`AttributeScopes.UIKitAttributes.KernAttribute`](attributescopes/uikitattributes/kernattribute.md)
- [`AttributeScopes.UIKitAttributes.LigatureAttribute`](attributescopes/uikitattributes/ligatureattribute.md)
- [`AttributeScopes.UIKitAttributes.ObliquenessAttribute`](attributescopes/uikitattributes/obliquenessattribute.md) *(deprecated)*
- [`AttributeScopes.UIKitAttributes.ParagraphStyleAttribute`](attributescopes/uikitattributes/paragraphstyleattribute.md)
- [`AttributeScopes.UIKitAttributes.ShadowAttribute`](attributescopes/uikitattributes/shadowattribute.md)
- [`AttributeScopes.UIKitAttributes.StrikethroughColorAttribute`](attributescopes/uikitattributes/strikethroughcolorattribute.md)
- [`AttributeScopes.UIKitAttributes.StrikethroughStyleAttribute`](attributescopes/uikitattributes/strikethroughstyleattribute.md)
- [`AttributeScopes.UIKitAttributes.StrokeColorAttribute`](attributescopes/uikitattributes/strokecolorattribute.md)
- [`AttributeScopes.UIKitAttributes.StrokeWidthAttribute`](attributescopes/uikitattributes/strokewidthattribute.md)
- [`AttributeScopes.UIKitAttributes.TextEffectAttribute`](attributescopes/uikitattributes/texteffectattribute.md)
- [`AttributeScopes.UIKitAttributes.TextItemTagAttribute`](attributescopes/uikitattributes/textitemtagattribute.md)
- [`AttributeScopes.UIKitAttributes.TrackingAttribute`](attributescopes/uikitattributes/trackingattribute.md)
- [`AttributeScopes.UIKitAttributes.UnderlineColorAttribute`](attributescopes/uikitattributes/underlinecolorattribute.md)
- [`AttributeScopes.UIKitAttributes.UnderlineStyleAttribute`](attributescopes/uikitattributes/underlinestyleattribute.md)

## See Also

### Accessing Attributes

- [`subscript(_:)`](attributecontainer/subscript(__)~a99b68.md) — Returns the attribute that corresponds to a specified key.
- [`subscript(dynamicMember:)`](attributecontainer/subscript(dynamicmember_)-657oj~9fb488.md) — Returns the attribute that corresponds to a specified key path.
- [`subscript(dynamicMember:)`](attributecontainer/subscript(dynamicmember_)-3jcvx~0664b8.md) — Returns the attribute container that corresponds to a specified key path.
- [`subscript(dynamicMember:)`](attributecontainer/subscript(dynamicmember_)-60ps5~4f5a4a.md) — Returns a modified attribute container as part of building a chain of attributes.
- [`subscript(dynamicMember:)`](attributecontainer/subscript(dynamicmember_)-swift.type.subscript~344663.md) — Returns a modified attribute container as part of building a chain of attributes, for use as a static method.
- [`AttributeContainer.Builder`](attributecontainer/builder.md) — A type that iteratively builds attribute containers by setting attribute values.
