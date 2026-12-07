---
title: "kCTFontRegistrationScopeAttribute"
path: /documentation/coretext/kctfontregistrationscopeattribute
url: https://developer.apple.com/documentation/coretext/kctfontregistrationscopeattribute
kind: var
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCTFontRegistrationScopeAttribute

*Global Variable*

The font descriptor’s registration scope.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCTFontRegistrationScopeAttribute: CFString
```

## Discussion

The value associated with this key is an integer represented as a [`CFNumber`](../corefoundation/cfnumber.md) object containing one of the [`CTFontManagerScope`](ctfontmanagerscope.md) enumerated values. A value of `NULL` can be returned for font descriptors that are not registered.

## See Also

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
