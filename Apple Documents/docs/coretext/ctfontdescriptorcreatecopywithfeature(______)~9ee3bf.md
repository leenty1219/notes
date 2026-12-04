---
title: "CTFontDescriptorCreateCopyWithFeature(_:_:_:)"
path: /documentation/coretext/ctfontdescriptorcreatecopywithfeature(_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontdescriptorcreatecopywithfeature(_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontDescriptorCreateCopyWithFeature(_:_:_:)

*Function*

Copies a font descriptor with new feature settings.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontDescriptorCreateCopyWithFeature(_ original: CTFontDescriptor, _ featureTypeIdentifier: CFNumber, _ featureSelectorIdentifier: CFNumber) -> CTFontDescriptor
```

## Parameters

- `original`: The original font descriptor.
- `featureTypeIdentifier`: The feature type identifier.
- `featureSelectorIdentifier`: The feature selector identifier.

## Return Value

A copy of the original font descriptor modified with the given feature settings.

## Discussion

This is a convenience method to toggle more easily the state of individual features.

## See Also

### Creating Font Descriptors

- [`CTFontDescriptorCreateWithNameAndSize(_:_:)`](ctfontdescriptorcreatewithnameandsize(____)~0a2d29.md) — Creates a new font descriptor with the provided PostScript name and size.
- [`CTFontDescriptorCreateWithAttributes(_:)`](ctfontdescriptorcreatewithattributes(__)~dc7de6.md) — Creates a new font descriptor reference from a dictionary of attributes.
- [`CTFontDescriptorCreateCopyWithAttributes(_:_:)`](ctfontdescriptorcreatecopywithattributes(____)~9a5c6a.md) — Creates a copy of the original font descriptor with new attributes.
- [`CTFontDescriptorCreateCopyWithVariation(_:_:_:)`](ctfontdescriptorcreatecopywithvariation(______)~d08c07.md) — Creates a copy of the original font descriptor with a new variation instance.
- [`CTFontDescriptorCreateCopyWithFamily(_:_:)`](ctfontdescriptorcreatecopywithfamily(____)~6bdb76.md) — Creates a copy of the font descriptor in the specified family based on the traits of the original.
- [`CTFontDescriptorCreateCopyWithSymbolicTraits(_:_:_:)`](ctfontdescriptorcreatecopywithsymbolictraits(______)~6a69c2.md) — Creates a copy of the font descriptor with the specified symbolic traits as the original.
- [`CTFontDescriptorCreateMatchingFontDescriptors(_:_:)`](ctfontdescriptorcreatematchingfontdescriptors(____)~5d96fa.md) — Returns an array of normalized font descriptors matching the provided descriptor.
- [`CTFontDescriptorCreateMatchingFontDescriptor(_:_:)`](ctfontdescriptorcreatematchingfontdescriptor(____)~2ed8d5.md) — Returns the single preferred matching font descriptor based on the original descriptor and system precedence.
