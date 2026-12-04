---
title: "CTFontDescriptorCreateCopyWithSymbolicTraits(_:_:_:)"
path: /documentation/coretext/ctfontdescriptorcreatecopywithsymbolictraits(_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontdescriptorcreatecopywithsymbolictraits(_:_:_:)
kind: func
module: Core Text
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontDescriptorCreateCopyWithSymbolicTraits(_:_:_:)

*Function*

Creates a copy of the font descriptor with the specified symbolic traits as the original.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontDescriptorCreateCopyWithSymbolicTraits(_ original: CTFontDescriptor, _ symTraitValue: CTFontSymbolicTraits, _ symTraitMask: CTFontSymbolicTraits) -> CTFontDescriptor?
```

## Parameters

- `original`: The original font descriptor.
- `symTraitValue`: The value of the symbolic traits.
- `symTraitMask`: The mask bits of the symbolic traits. This parameter represents a bitfield that indicates which traits should be changed and which should be taken from the original font descriptor.

## Return Value

Returns a new font descriptor reference in the same family with the given symbolic traits, or `NULL` if no matching font descriptor is found in the system.

## Discussion

This bitfield of `symTraitValue` parameter indicates the desired value for the traits specified by the `symTraitMask` parameter. Used in conjunction, they can allow for trait removal as well as addition.

## See Also

### Creating Font Descriptors

- [`CTFontDescriptorCreateWithNameAndSize(_:_:)`](ctfontdescriptorcreatewithnameandsize(____)~0a2d29.md) — Creates a new font descriptor with the provided PostScript name and size.
- [`CTFontDescriptorCreateWithAttributes(_:)`](ctfontdescriptorcreatewithattributes(__)~dc7de6.md) — Creates a new font descriptor reference from a dictionary of attributes.
- [`CTFontDescriptorCreateCopyWithAttributes(_:_:)`](ctfontdescriptorcreatecopywithattributes(____)~9a5c6a.md) — Creates a copy of the original font descriptor with new attributes.
- [`CTFontDescriptorCreateCopyWithVariation(_:_:_:)`](ctfontdescriptorcreatecopywithvariation(______)~d08c07.md) — Creates a copy of the original font descriptor with a new variation instance.
- [`CTFontDescriptorCreateCopyWithFeature(_:_:_:)`](ctfontdescriptorcreatecopywithfeature(______)~9ee3bf.md) — Copies a font descriptor with new feature settings.
- [`CTFontDescriptorCreateCopyWithFamily(_:_:)`](ctfontdescriptorcreatecopywithfamily(____)~6bdb76.md) — Creates a copy of the font descriptor in the specified family based on the traits of the original.
- [`CTFontDescriptorCreateMatchingFontDescriptors(_:_:)`](ctfontdescriptorcreatematchingfontdescriptors(____)~5d96fa.md) — Returns an array of normalized font descriptors matching the provided descriptor.
- [`CTFontDescriptorCreateMatchingFontDescriptor(_:_:)`](ctfontdescriptorcreatematchingfontdescriptor(____)~2ed8d5.md) — Returns the single preferred matching font descriptor based on the original descriptor and system precedence.
