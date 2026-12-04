---
title: "CTFontDescriptor"
path: /documentation/coretext/ctfontdescriptor
url: https://developer.apple.com/documentation/coretext/ctfontdescriptor
kind: class
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFontDescriptor

*Class*

A font descriptor.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CTFontDescriptor
```

## Overview

A font descriptor is a dictionary of attributes (such as name, point size, and variation) that can completely specify a font.

A font descriptor can be an incomplete specification, in which case the system chooses the most appropriate font to match the given attributes.

## Topics

### Creating Font Descriptors

- [`CTFontDescriptorCreateWithNameAndSize(_:_:)`](ctfontdescriptorcreatewithnameandsize(____)~0a2d29.md) — Creates a new font descriptor with the provided PostScript name and size.
- [`CTFontDescriptorCreateWithAttributes(_:)`](ctfontdescriptorcreatewithattributes(__)~dc7de6.md) — Creates a new font descriptor reference from a dictionary of attributes.
- [`CTFontDescriptorCreateCopyWithAttributes(_:_:)`](ctfontdescriptorcreatecopywithattributes(____)~9a5c6a.md) — Creates a copy of the original font descriptor with new attributes.
- [`CTFontDescriptorCreateCopyWithVariation(_:_:_:)`](ctfontdescriptorcreatecopywithvariation(______)~d08c07.md) — Creates a copy of the original font descriptor with a new variation instance.
- [`CTFontDescriptorCreateCopyWithFeature(_:_:_:)`](ctfontdescriptorcreatecopywithfeature(______)~9ee3bf.md) — Copies a font descriptor with new feature settings.
- [`CTFontDescriptorCreateCopyWithFamily(_:_:)`](ctfontdescriptorcreatecopywithfamily(____)~6bdb76.md) — Creates a copy of the font descriptor in the specified family based on the traits of the original.
- [`CTFontDescriptorCreateCopyWithSymbolicTraits(_:_:_:)`](ctfontdescriptorcreatecopywithsymbolictraits(______)~6a69c2.md) — Creates a copy of the font descriptor with the specified symbolic traits as the original.
- [`CTFontDescriptorCreateMatchingFontDescriptors(_:_:)`](ctfontdescriptorcreatematchingfontdescriptors(____)~5d96fa.md) — Returns an array of normalized font descriptors matching the provided descriptor.
- [`CTFontDescriptorCreateMatchingFontDescriptor(_:_:)`](ctfontdescriptorcreatematchingfontdescriptor(____)~2ed8d5.md) — Returns the single preferred matching font descriptor based on the original descriptor and system precedence.

### Getting Attributes

- [`CTFontDescriptorCopyAttributes(_:)`](ctfontdescriptorcopyattributes(__)~cf992b.md) — Returns the attributes dictionary of the font descriptor.
- [`CTFontDescriptorCopyAttribute(_:_:)`](ctfontdescriptorcopyattribute(____)~bc6d44.md) — Returns the value associated with an arbitrary attribute.
- [`CTFontDescriptorCopyLocalizedAttribute(_:_:_:)`](ctfontdescriptorcopylocalizedattribute(______)~c095cf.md) — Returns a localized value for the requested attribute, if available.

### Getting the Font Descriptor Type

- [`CTFontDescriptorGetTypeID()`](ctfontdescriptorgettypeid().md) — Returns the type identifier for Core Text font descriptor references.

### Accessing Font Attributes

- [Font Attributes](font-attributes.md) — The keys for accessing font attributes from a font descriptor.
- [`CTFontOrientation`](ctfontorientation.md) — The intended rendering orientation of the font for obtaining glyph metrics.
- [`CTFontFormat`](ctfontformat.md) — The recognized format of the font.
- [`CTFontPriority`](ctfontpriority.md) — The priority of font descriptors when resolving duplicates and sorting match results.

### Accessing Font Traits

- [Font Traits](font-traits.md) — The keys for accessing font traits from a font descriptor.
- [Font Class Mask Shift Constants](font-class-mask-shift-constants.md) — These constants represent the font class mask shift.
- [`CTFontSymbolicTraits`](ctfontsymbolictraits.md) — The symbolic representation of stylistic font attributes.
- [`CTFontStylisticClass`](ctfontstylisticclass.md) — The stylistic class values of the font.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Opaque Types

- [`CTFont`](ctfont.md) — A font object.
- [`CTFontCollection`](ctfontcollection.md) — A font collection.
- [`CTFrame`](ctframe.md) — A frame.
- [`CTFramesetter`](ctframesetter.md) — Generate text frames.
- [`CTGlyphInfo`](ctglyphinfo.md) — Override a font’s specified mapping from Unicode to the glyph ID.
- [`CTLine`](ctline.md) — A line of text.
- [`CTParagraphStyle`](ctparagraphstyle.md) — Paragraph or ruler attributes in an attributed string.
- [`CTRun`](ctrun.md) — A glyph run.
- [`CTRunDelegate`](ctrundelegate.md) — A run delegate.
- [`CTTextTab`](cttexttab.md) — A tab in a paragraph style, storing an alignment type and location.
- [`CTTypesetter`](cttypesetter.md) — A typesetter which performs line layout.
