---
title: "CTFontCollectionCreateMutableCopy(_:)"
path: /documentation/coretext/ctfontcollectioncreatemutablecopy(_:)
url: https://developer.apple.com/documentation/coretext/ctfontcollectioncreatemutablecopy(_:)
kind: func
module: Core Text
platforms: "macOS 10.7+"
---

# CTFontCollectionCreateMutableCopy(_:)

*Function*

Creates a mutable copy of the original collection.

**Availability:** macOS 10.7+

```swift
func CTFontCollectionCreateMutableCopy(_ original: CTFontCollection) -> CTMutableFontCollection
```

## Parameters

- `original`: The original font collection reference.

## Return Value

A mutable copy of the original font collection.

## See Also

### Creating Font Collections

- [`CTFontCollectionCreateFromAvailableFonts(_:)`](ctfontcollectioncreatefromavailablefonts(__)~f03fac.md) — Returns a new font collection containing all available fonts.
- [`CTFontCollectionCreateWithFontDescriptors(_:_:)`](ctfontcollectioncreatewithfontdescriptors(____)~48a756.md) — Returns a new font collection based on the given array of font descriptors.
- [`CTFontCollectionCreateCopyWithFontDescriptors(_:_:_:)`](ctfontcollectioncreatecopywithfontdescriptors(______)~210cae.md) — Returns a copy of the original collection augmented with the given new font descriptors.
