---
title: "kCTFontFormatAttribute"
path: /documentation/coretext/kctfontformatattribute
url: https://developer.apple.com/documentation/coretext/kctfontformatattribute
kind: var
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCTFontFormatAttribute

*Global Variable*

The recognized format of the font.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCTFontFormatAttribute: CFString
```

## Discussion

The value associated with this key is an integer represented as a [`CFNumber`](../corefoundation/cfnumber.md) object containing one of the constants in [`CTFontFormat`](ctfontformat.md).

## See Also

### Related Documentation

- [`CTFontFormat`](ctfontformat.md) — The recognized format of the font.

### Font Attribute Keys

- [`kCTFontURLAttribute`](kctfonturlattribute.md) — The font URL from the font descriptor.
- [`kCTFontNameAttribute`](kctfontnameattribute.md) — The PostScript name from the font descriptor.
- [`kCTFontDisplayNameAttribute`](kctfontdisplaynameattribute.md) — The name used to display the font.
- [`kCTFontFamilyNameAttribute`](kctfontfamilynameattribute.md) — The font family name from the font descriptor.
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
