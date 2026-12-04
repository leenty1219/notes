---
title: "CTFontCollectionCreateMatchingFontDescriptorsForFamily(_:_:_:)"
path: /documentation/coretext/ctfontcollectioncreatematchingfontdescriptorsforfamily(_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcollectioncreatematchingfontdescriptorsforfamily(_:_:_:)
kind: func
module: Core Text
platforms: "macOS 10.7+"
---

# CTFontCollectionCreateMatchingFontDescriptorsForFamily(_:_:_:)

*Function*

Retrieves an array of font descriptors that match the specified family, one descriptor for each style in the collection.

**Availability:** macOS 10.7+

```swift
func CTFontCollectionCreateMatchingFontDescriptorsForFamily(_ collection: CTFontCollection, _ familyName: CFString, _ options: CFDictionary?) -> CFArray?
```

## Parameters

- `collection`: The font collection reference.
- `familyName`: The font family name.
- `options`: The options dictionary.

## Return Value

An array of [`CTFontDescriptor`](ctfontdescriptor.md) objects that match the specified family in the collection, or `NULL` if there are none.

## See Also

### Getting Font Descriptors

- [`CTFontCollectionCreateMatchingFontDescriptors(_:)`](ctfontcollectioncreatematchingfontdescriptors(__)~9a8efb.md) — Returns an array of font descriptors matching the collection.
- [`CTFontCollectionCreateMatchingFontDescriptorsWithOptions(_:_:)`](ctfontcollectioncreatematchingfontdescriptorswithoptions(____)~4a90f4.md) — Creates an array of font descriptors that match the specified collection.
- [`CTFontCollectionCreateMatchingFontDescriptorsSortedWithCallback(_:_:_:)`](ctfontcollectioncreatematchingfontdescriptorssortedwithcallback(______)~95fe03.md) — Returns the array of matching font descriptors sorted with the callback function.
- [`CTFontCollectionSortDescriptorsCallback`](ctfontcollectionsortdescriptorscallback.md) — The collection sorting callback type.
