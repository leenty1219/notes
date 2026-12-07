---
title: "CTFontCollectionCreateMatchingFontDescriptors(_:)"
path: /documentation/coretext/ctfontcollectioncreatematchingfontdescriptors(_:)
url: https://developer.apple.com/documentation/coretext/ctfontcollectioncreatematchingfontdescriptors(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCollectionCreateMatchingFontDescriptors(_:)

*Function*

Returns an array of font descriptors matching the collection.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCollectionCreateMatchingFontDescriptors(_ collection: CTFontCollection) -> CFArray?
```

## Parameters

- `collection`: The font collection reference.

## Return Value

A retained reference to an array of normalized font descriptors matching the collection definition.

## See Also

### Getting Font Descriptors

- [`CTFontCollectionCreateMatchingFontDescriptorsWithOptions(_:_:)`](ctfontcollectioncreatematchingfontdescriptorswithoptions(____)~4a90f4.md) — Creates an array of font descriptors that match the specified collection.
- [`CTFontCollectionCreateMatchingFontDescriptorsSortedWithCallback(_:_:_:)`](ctfontcollectioncreatematchingfontdescriptorssortedwithcallback(______)~95fe03.md) — Returns the array of matching font descriptors sorted with the callback function.
- [`CTFontCollectionCreateMatchingFontDescriptorsForFamily(_:_:_:)`](ctfontcollectioncreatematchingfontdescriptorsforfamily(______)~9fff0d.md) — Retrieves an array of font descriptors that match the specified family, one descriptor for each style in the collection.
- [`CTFontCollectionSortDescriptorsCallback`](ctfontcollectionsortdescriptorscallback.md) — The collection sorting callback type.
