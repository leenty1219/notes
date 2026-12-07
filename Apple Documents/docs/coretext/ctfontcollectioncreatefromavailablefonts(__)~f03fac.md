---
title: "CTFontCollectionCreateFromAvailableFonts(_:)"
path: /documentation/coretext/ctfontcollectioncreatefromavailablefonts(_:)
url: https://developer.apple.com/documentation/coretext/ctfontcollectioncreatefromavailablefonts(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCollectionCreateFromAvailableFonts(_:)

*Function*

Returns a new font collection containing all available fonts.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCollectionCreateFromAvailableFonts(_ options: CFDictionary?) -> CTFontCollection
```

## Parameters

- `options`: The options dictionary. For possible values, see Constants.

## Return Value

A new collection containing all fonts available to the current application.

## See Also

### Creating Font Collections

- [`CTFontCollectionCreateWithFontDescriptors(_:_:)`](ctfontcollectioncreatewithfontdescriptors(____)~48a756.md) — Returns a new font collection based on the given array of font descriptors.
- [`CTFontCollectionCreateCopyWithFontDescriptors(_:_:_:)`](ctfontcollectioncreatecopywithfontdescriptors(______)~210cae.md) — Returns a copy of the original collection augmented with the given new font descriptors.
- [`CTFontCollectionCreateMutableCopy(_:)`](ctfontcollectioncreatemutablecopy(__)~06ea18.md) — Creates a mutable copy of the original collection.
