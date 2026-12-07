---
title: "CTFontCollection"
path: /documentation/coretext/ctfontcollection
url: https://developer.apple.com/documentation/coretext/ctfontcollection
kind: class
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFontCollection

*Class*

A font collection.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CTFontCollection
```

## Overview

A font collection represents a group of font descriptors taken together as a single object.

Font collections provide the capabilities of font enumeration, access to global and custom font collections, and access to the font descriptors comprising the collection.

## Topics

### Creating Font Collections

- [`CTFontCollectionCreateFromAvailableFonts(_:)`](ctfontcollectioncreatefromavailablefonts(__)~f03fac.md) — Returns a new font collection containing all available fonts.
- [`CTFontCollectionCreateWithFontDescriptors(_:_:)`](ctfontcollectioncreatewithfontdescriptors(____)~48a756.md) — Returns a new font collection based on the given array of font descriptors.
- [`CTFontCollectionCreateCopyWithFontDescriptors(_:_:_:)`](ctfontcollectioncreatecopywithfontdescriptors(______)~210cae.md) — Returns a copy of the original collection augmented with the given new font descriptors.
- [`CTFontCollectionCreateMutableCopy(_:)`](ctfontcollectioncreatemutablecopy(__)~06ea18.md) — Creates a mutable copy of the original collection.

### Excluding and Including Font Descriptors

- [`CTFontCollectionCopyExclusionDescriptors(_:)`](ctfontcollectioncopyexclusiondescriptors(__)~1629a7.md) — Retrieves the array of descriptors to exclude from the match.
- [`CTFontCollectionCopyQueryDescriptors(_:)`](ctfontcollectioncopyquerydescriptors(__)~e203cd.md) — Retrieves the array of descriptors for font matching.
- [`CTFontCollectionSetExclusionDescriptors(_:_:)`](ctfontcollectionsetexclusiondescriptors(____)~1cc026.md) — Replaces the array of descriptors to exclude from the match.
- [`CTFontCollectionSetQueryDescriptors(_:_:)`](ctfontcollectionsetquerydescriptors(____)~1fe34f.md) — Replaces the array of descriptors for font matching.

### Getting Font Descriptors

- [`CTFontCollectionCreateMatchingFontDescriptors(_:)`](ctfontcollectioncreatematchingfontdescriptors(__)~9a8efb.md) — Returns an array of font descriptors matching the collection.
- [`CTFontCollectionCreateMatchingFontDescriptorsWithOptions(_:_:)`](ctfontcollectioncreatematchingfontdescriptorswithoptions(____)~4a90f4.md) — Creates an array of font descriptors that match the specified collection.
- [`CTFontCollectionCreateMatchingFontDescriptorsSortedWithCallback(_:_:_:)`](ctfontcollectioncreatematchingfontdescriptorssortedwithcallback(______)~95fe03.md) — Returns the array of matching font descriptors sorted with the callback function.
- [`CTFontCollectionCreateMatchingFontDescriptorsForFamily(_:_:_:)`](ctfontcollectioncreatematchingfontdescriptorsforfamily(______)~9fff0d.md) — Retrieves an array of font descriptors that match the specified family, one descriptor for each style in the collection.
- [`CTFontCollectionSortDescriptorsCallback`](ctfontcollectionsortdescriptorscallback.md) — The collection sorting callback type.

### Get Font Descriptor Attributes

- [`CTFontCollectionCopyFontAttribute(_:_:_:)`](ctfontcollectioncopyfontattribute(______)~46cda1.md) — Retrieves an array of font descriptor attribute values.
- [`CTFontCollectionCopyFontAttributes(_:_:_:)`](ctfontcollectioncopyfontattributes(______)~8bdf4c.md) — Retrieves an array of dictionaries containing font descriptor attribute values.

### Getting the Type Identifier

- [`CTFontCollectionGetTypeID()`](ctfontcollectiongettypeid().md) — Returns the type identifier for Core Text font collection references.

### Data Types

- [`CTMutableFontCollection`](ctmutablefontcollection.md) — A reference to a mutable font collection.

### Constants

- [`kCTFontCollectionRemoveDuplicatesOption`](kctfontcollectionremoveduplicatesoption.md)
- [`CTFontCollectionCopyOptions`](ctfontcollectioncopyoptions.md) — Option bits for use with CTFontCollectionCopyFontAttribute(s).

## Relationships

### Inherited By

- [`CTMutableFontCollection`](ctmutablefontcollection.md) — A reference to a mutable font collection.

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Opaque Types

- [`CTFont`](ctfont.md) — A font object.
- [`CTFontDescriptor`](ctfontdescriptor.md) — A font descriptor.
- [`CTFrame`](ctframe.md) — A frame.
- [`CTFramesetter`](ctframesetter.md) — Generate text frames.
- [`CTGlyphInfo`](ctglyphinfo.md) — Override a font’s specified mapping from Unicode to the glyph ID.
- [`CTLine`](ctline.md) — A line of text.
- [`CTParagraphStyle`](ctparagraphstyle.md) — Paragraph or ruler attributes in an attributed string.
- [`CTRun`](ctrun.md) — A glyph run.
- [`CTRunDelegate`](ctrundelegate.md) — A run delegate.
- [`CTTextTab`](cttexttab.md) — A tab in a paragraph style, storing an alignment type and location.
- [`CTTypesetter`](cttypesetter.md) — A typesetter which performs line layout.
