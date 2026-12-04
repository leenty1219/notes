---
title: "CTFontCollectionCreateMatchingFontDescriptorsWithOptions(_:_:)"
path: /documentation/coretext/ctfontcollectioncreatematchingfontdescriptorswithoptions(_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcollectioncreatematchingfontdescriptorswithoptions(_:_:)
kind: func
module: Core Text
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# CTFontCollectionCreateMatchingFontDescriptorsWithOptions(_:_:)

*Function*

Creates an array of font descriptors that match the specified collection.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
func CTFontCollectionCreateMatchingFontDescriptorsWithOptions(_ collection: CTFontCollection, _ options: CFDictionary?) -> CFArray?
```

## Parameters

- `collection`: The font collection reference.
- `options`: The options dictionary. Passing in `NULL` returns the same results as calling [`CTFontCollectionCreateMatchingFontDescriptors(_:)`](ctfontcollectioncreatematchingfontdescriptors(__)~9a8efb.md), which uses the options specified during the collection’s creation.

## Return Value

An array of [`CTFontDescriptor`](ctfontdescriptor.md) objects that match the collection definition, or `NULL` if there are none.

## See Also

### Getting Font Descriptors

- [`CTFontCollectionCreateMatchingFontDescriptors(_:)`](ctfontcollectioncreatematchingfontdescriptors(__)~9a8efb.md) — Returns an array of font descriptors matching the collection.
- [`CTFontCollectionCreateMatchingFontDescriptorsSortedWithCallback(_:_:_:)`](ctfontcollectioncreatematchingfontdescriptorssortedwithcallback(______)~95fe03.md) — Returns the array of matching font descriptors sorted with the callback function.
- [`CTFontCollectionCreateMatchingFontDescriptorsForFamily(_:_:_:)`](ctfontcollectioncreatematchingfontdescriptorsforfamily(______)~9fff0d.md) — Retrieves an array of font descriptors that match the specified family, one descriptor for each style in the collection.
- [`CTFontCollectionSortDescriptorsCallback`](ctfontcollectionsortdescriptorscallback.md) — The collection sorting callback type.
