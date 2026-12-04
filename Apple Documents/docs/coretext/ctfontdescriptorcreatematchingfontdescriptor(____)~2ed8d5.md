---
title: "CTFontDescriptorCreateMatchingFontDescriptor(_:_:)"
path: /documentation/coretext/ctfontdescriptorcreatematchingfontdescriptor(_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontdescriptorcreatematchingfontdescriptor(_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontDescriptorCreateMatchingFontDescriptor(_:_:)

*Function*

Returns the single preferred matching font descriptor based on the original descriptor and system precedence.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontDescriptorCreateMatchingFontDescriptor(_ descriptor: CTFontDescriptor, _ mandatoryAttributes: CFSet?) -> CTFontDescriptor?
```

## Parameters

- `descriptor`: The original font descriptor.
- `mandatoryAttributes`: A set of attribute keys which must be identically matched in any returned font descriptors. May be `NULL`.

## Return Value

A retained, normalized font descriptor matching the attributes present in `descriptor`.

## Discussion

The original descriptor may be returned in normalized form. The caller is responsible for releasing the result. In the context of font descriptors, *normalized* infers that the input values were matched up with actual existing fonts, and the descriptors for those existing fonts are the returned normalized descriptors.

## See Also

### Creating Font Descriptors

- [`CTFontDescriptorCreateWithNameAndSize(_:_:)`](ctfontdescriptorcreatewithnameandsize(____)~0a2d29.md) — Creates a new font descriptor with the provided PostScript name and size.
- [`CTFontDescriptorCreateWithAttributes(_:)`](ctfontdescriptorcreatewithattributes(__)~dc7de6.md) — Creates a new font descriptor reference from a dictionary of attributes.
- [`CTFontDescriptorCreateCopyWithAttributes(_:_:)`](ctfontdescriptorcreatecopywithattributes(____)~9a5c6a.md) — Creates a copy of the original font descriptor with new attributes.
- [`CTFontDescriptorCreateCopyWithVariation(_:_:_:)`](ctfontdescriptorcreatecopywithvariation(______)~d08c07.md) — Creates a copy of the original font descriptor with a new variation instance.
- [`CTFontDescriptorCreateCopyWithFeature(_:_:_:)`](ctfontdescriptorcreatecopywithfeature(______)~9ee3bf.md) — Copies a font descriptor with new feature settings.
- [`CTFontDescriptorCreateCopyWithFamily(_:_:)`](ctfontdescriptorcreatecopywithfamily(____)~6bdb76.md) — Creates a copy of the font descriptor in the specified family based on the traits of the original.
- [`CTFontDescriptorCreateCopyWithSymbolicTraits(_:_:_:)`](ctfontdescriptorcreatecopywithsymbolictraits(______)~6a69c2.md) — Creates a copy of the font descriptor with the specified symbolic traits as the original.
- [`CTFontDescriptorCreateMatchingFontDescriptors(_:_:)`](ctfontdescriptorcreatematchingfontdescriptors(____)~5d96fa.md) — Returns an array of normalized font descriptors matching the provided descriptor.
