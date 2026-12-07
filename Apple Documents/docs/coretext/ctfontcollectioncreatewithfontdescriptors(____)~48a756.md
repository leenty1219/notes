---
title: "CTFontCollectionCreateWithFontDescriptors(_:_:)"
path: /documentation/coretext/ctfontcollectioncreatewithfontdescriptors(_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcollectioncreatewithfontdescriptors(_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCollectionCreateWithFontDescriptors(_:_:)

*Function*

Returns a new font collection based on the given array of font descriptors.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCollectionCreateWithFontDescriptors(_ queryDescriptors: CFArray?, _ options: CFDictionary?) -> CTFontCollection
```

## Parameters

- `queryDescriptors`: An array of font descriptors.
- `options`: The options dictionary. For possible values, see Constants.

## Return Value

A new font collection based on the provided font descriptors.

## Discussion

The contents of the returned collection are defined by matching the provided descriptors against all available font descriptors.

## See Also

### Creating Font Collections

- [`CTFontCollectionCreateFromAvailableFonts(_:)`](ctfontcollectioncreatefromavailablefonts(__)~f03fac.md) — Returns a new font collection containing all available fonts.
- [`CTFontCollectionCreateCopyWithFontDescriptors(_:_:_:)`](ctfontcollectioncreatecopywithfontdescriptors(______)~210cae.md) — Returns a copy of the original collection augmented with the given new font descriptors.
- [`CTFontCollectionCreateMutableCopy(_:)`](ctfontcollectioncreatemutablecopy(__)~06ea18.md) — Creates a mutable copy of the original collection.
