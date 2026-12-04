---
title: "AttributeScopes.UIKitAttributes"
path: /documentation/foundation/attributescopes/uikitattributes
url: https://developer.apple.com/documentation/foundation/attributescopes/uikitattributes
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeScopes.UIKitAttributes

*Structure*

Attribute scopes that UIKit defines.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct UIKitAttributes
```

## Topics

### Using Color Attributes

- [`backgroundColor`](uikitattributes/backgroundcolor.md) — A property for accessing a background color attribute.
- [`foregroundColor`](uikitattributes/foregroundcolor.md) — A property for accessing a foreground color attribute.

### Using Font and Layout Attributes

- [`font`](uikitattributes/font.md) — A property for accessing a font attribute.
- [`kern`](uikitattributes/kern.md) — A property for accessing a kerning attribute.
- [`ligature`](uikitattributes/ligature.md) — A property for accessing a ligature attribute.
- [`tracking`](uikitattributes/tracking.md) — A property for accessing a tracking attribute.

### Using Text Styling Attributes

- [`baselineOffset`](uikitattributes/baselineoffset.md) — A property for accessing a baseline offset attribute.
- [`obliqueness`](uikitattributes/obliqueness.md) — A property for accessing an obliqueness attribute. *(deprecated)*
- [`paragraphStyle`](uikitattributes/paragraphstyle.md) — A property for accessing a paragraph style attribute.
- [`shadow`](uikitattributes/shadow.md) — A property for accessing a shadow attribute.
- [`strikethroughColor`](uikitattributes/strikethroughcolor.md) — A property for accessing a strikethrough color attribute.
- [`strikethroughStyle`](uikitattributes/strikethroughstyle.md) — A property for accessing a strikethrough style attribute.
- [`strokeColor`](uikitattributes/strokecolor.md) — A property for accessing a stroke color attribute.
- [`strokeWidth`](uikitattributes/strokewidth.md) — A property for accessing a stroke width attribute.
- [`textEffect`](uikitattributes/texteffect.md) — A property for accessing a text effect attribute.
- [`underlineColor`](uikitattributes/underlinecolor.md) — A property for accessing an underline color attribute.
- [`underlineStyle`](uikitattributes/underlinestyle.md) — A property for accessing an underline style attribute.

### Using Attachments and Expansions

- [`attachment`](uikitattributes/attachment.md) — A property for accessing an attachment attribute.
- [`expansion`](uikitattributes/expansion.md) — A property for accessing an expansion attribute. *(deprecated)*

### Using Foundation Attributes

- [`foundation`](uikitattributes/foundation.md) — A property for accessing attributes defined by the Foundation framework.

### Instance Properties

- [`accessibility`](uikitattributes/accessibility.md)
- [`adaptiveImageGlyph`](uikitattributes/adaptiveimageglyph.md)
- [`textItemTag`](uikitattributes/textitemtag.md)

### Enumerations

- [`AttributeScopes.UIKitAttributes.AdaptiveImageGlyphAttribute`](uikitattributes/adaptiveimageglyphattribute.md)
- [`AttributeScopes.UIKitAttributes.AttachmentAttribute`](uikitattributes/attachmentattribute.md)
- [`AttributeScopes.UIKitAttributes.BackgroundColorAttribute`](uikitattributes/backgroundcolorattribute.md)
- [`AttributeScopes.UIKitAttributes.BaselineOffsetAttribute`](uikitattributes/baselineoffsetattribute.md)
- [`AttributeScopes.UIKitAttributes.ExpansionAttribute`](uikitattributes/expansionattribute.md) *(deprecated)*
- [`AttributeScopes.UIKitAttributes.FontAttribute`](uikitattributes/fontattribute.md)
- [`AttributeScopes.UIKitAttributes.ForegroundColorAttribute`](uikitattributes/foregroundcolorattribute.md)
- [`AttributeScopes.UIKitAttributes.KernAttribute`](uikitattributes/kernattribute.md)
- [`AttributeScopes.UIKitAttributes.LigatureAttribute`](uikitattributes/ligatureattribute.md)
- [`AttributeScopes.UIKitAttributes.ObliquenessAttribute`](uikitattributes/obliquenessattribute.md) *(deprecated)*
- [`AttributeScopes.UIKitAttributes.ParagraphStyleAttribute`](uikitattributes/paragraphstyleattribute.md)
- [`AttributeScopes.UIKitAttributes.ShadowAttribute`](uikitattributes/shadowattribute.md)
- [`AttributeScopes.UIKitAttributes.StrikethroughColorAttribute`](uikitattributes/strikethroughcolorattribute.md)
- [`AttributeScopes.UIKitAttributes.StrikethroughStyleAttribute`](uikitattributes/strikethroughstyleattribute.md)
- [`AttributeScopes.UIKitAttributes.StrokeColorAttribute`](uikitattributes/strokecolorattribute.md)
- [`AttributeScopes.UIKitAttributes.StrokeWidthAttribute`](uikitattributes/strokewidthattribute.md)
- [`AttributeScopes.UIKitAttributes.TextEffectAttribute`](uikitattributes/texteffectattribute.md)
- [`AttributeScopes.UIKitAttributes.TextItemTagAttribute`](uikitattributes/textitemtagattribute.md)
- [`AttributeScopes.UIKitAttributes.TrackingAttribute`](uikitattributes/trackingattribute.md)
- [`AttributeScopes.UIKitAttributes.UnderlineColorAttribute`](uikitattributes/underlinecolorattribute.md)
- [`AttributeScopes.UIKitAttributes.UnderlineStyleAttribute`](uikitattributes/underlinestyleattribute.md)

## Relationships

### Conforms To

- [`AttributeScope`](../attributescope.md) — A type that organizes attributes into a grouping, and supports dynamic member lookup and serialization of attribute keys.
- [`DecodingConfigurationProviding`](../decodingconfigurationproviding.md) — A protocol whose conformers provide a configuration instance to help decode types that don’t support encoding by themselves.
- [`EncodingConfigurationProviding`](../encodingconfigurationproviding.md) — A protocol whose conformers provide a configuration instance to help encode types that don’t support encoding by themselves.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### UIKit-Defined Attributes

- [`uiKit`](uikit.md) — A property for accessing the attribute scopes that UIKit defines.
