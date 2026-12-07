---
title: "kCTFontFamilyNameAttribute"
path: /documentation/coretext/kctfontfamilynameattribute
url: https://developer.apple.com/documentation/coretext/kctfontfamilynameattribute
kind: var
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCTFontFamilyNameAttribute

*Global Variable*

The font family name from the font descriptor.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCTFontFamilyNameAttribute: CFString
```

## Discussion

The value associated with this key is a [`CFString`](../corefoundation/cfstring.md) object.

## See Also

### Font Attribute Keys

- [`kCTFontURLAttribute`](kctfonturlattribute.md) — The font URL from the font descriptor.
- [`kCTFontNameAttribute`](kctfontnameattribute.md) — The PostScript name from the font descriptor.
- [`kCTFontDisplayNameAttribute`](kctfontdisplaynameattribute.md) — The name used to display the font.
- [`kCTFontStyleNameAttribute`](kctfontstylenameattribute.md) — The style name of the font.
- [`kCTFontTraitsAttribute`](kctfonttraitsattribute.md) — The dictionary of font traits for stylistic information.
- [`kCTFontVariationAttribute`](kctfontvariationattribute.md) — The dictionary of font variation.
- [`kCTFontSizeAttribute`](kctfontsizeattribute.md) — The font point size.
- [`kCTFontMatrixAttribute`](kctfontmatrixattribute.md) — The font transformation matrix when creating a font.
- [`kCTFontCascadeListAttribute`](kctfontcascadelistattribute.md) — The cascade list used for a font reference.
- [`kCTFontCharacterSetAttribute`](kctfontcharactersetattribute.md) — The Unicode character coverage set for a font reference.
- [`kCTFontLanguagesAttribute`](kctfontlanguagesattribute.md) — A list of covered languages for a font reference.
- [`kCTFontBaselineAdjustAttribute`](kctfontbaselineadjustattribute.md) — The baseline adjustment for a font reference.
- [`kCTFontMacintoshEncodingsAttribute`](kctfontmacintoshencodingsattribute.md) — The Macintosh encodings for a font reference.
- [`kCTFontFeaturesAttribute`](kctfontfeaturesattribute.md) — The font features for a font reference.
- [`kCTFontFeatureSettingsAttribute`](kctfontfeaturesettingsattribute.md) — The font features settings for a font reference.
