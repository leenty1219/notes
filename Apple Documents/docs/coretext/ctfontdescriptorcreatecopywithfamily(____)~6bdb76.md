---
title: "CTFontDescriptorCreateCopyWithFamily(_:_:)"
path: /documentation/coretext/ctfontdescriptorcreatecopywithfamily(_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontdescriptorcreatecopywithfamily(_:_:)
kind: func
module: Core Text
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontDescriptorCreateCopyWithFamily(_:_:)

*Function*

Creates a copy of the font descriptor in the specified family based on the traits of the original.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontDescriptorCreateCopyWithFamily(_ original: CTFontDescriptor, _ family: CFString) -> CTFontDescriptor?
```

## Parameters

- `original`: The original font descriptor.
- `family`: The name of the desired family.

## Return Value

A new font descriptor with the original traits in the given family, or `NULL` if no matching font descriptor is found in the system.

## See Also

### Creating Font Descriptors

- [`CTFontDescriptorCreateWithNameAndSize(_:_:)`](ctfontdescriptorcreatewithnameandsize(____)~0a2d29.md) — Creates a new font descriptor with the provided PostScript name and size.
- [`CTFontDescriptorCreateWithAttributes(_:)`](ctfontdescriptorcreatewithattributes(__)~dc7de6.md) — Creates a new font descriptor reference from a dictionary of attributes.
- [`CTFontDescriptorCreateCopyWithAttributes(_:_:)`](ctfontdescriptorcreatecopywithattributes(____)~9a5c6a.md) — Creates a copy of the original font descriptor with new attributes.
- [`CTFontDescriptorCreateCopyWithVariation(_:_:_:)`](ctfontdescriptorcreatecopywithvariation(______)~d08c07.md) — Creates a copy of the original font descriptor with a new variation instance.
- [`CTFontDescriptorCreateCopyWithFeature(_:_:_:)`](ctfontdescriptorcreatecopywithfeature(______)~9ee3bf.md) — Copies a font descriptor with new feature settings.
- [`CTFontDescriptorCreateCopyWithSymbolicTraits(_:_:_:)`](ctfontdescriptorcreatecopywithsymbolictraits(______)~6a69c2.md) — Creates a copy of the font descriptor with the specified symbolic traits as the original.
- [`CTFontDescriptorCreateMatchingFontDescriptors(_:_:)`](ctfontdescriptorcreatematchingfontdescriptors(____)~5d96fa.md) — Returns an array of normalized font descriptors matching the provided descriptor.
- [`CTFontDescriptorCreateMatchingFontDescriptor(_:_:)`](ctfontdescriptorcreatematchingfontdescriptor(____)~2ed8d5.md) — Returns the single preferred matching font descriptor based on the original descriptor and system precedence.
