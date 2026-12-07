---
title: "CTFontCollectionCreateMatchingFontDescriptorsSortedWithCallback(_:_:_:)"
path: /documentation/coretext/ctfontcollectioncreatematchingfontdescriptorssortedwithcallback(_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcollectioncreatematchingfontdescriptorssortedwithcallback(_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCollectionCreateMatchingFontDescriptorsSortedWithCallback(_:_:_:)

*Function*

Returns the array of matching font descriptors sorted with the callback function.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCollectionCreateMatchingFontDescriptorsSortedWithCallback(_ collection: CTFontCollection, _ sortCallback: CTFontCollectionSortDescriptorsCallback?, _ refCon: UnsafeMutableRawPointer?) -> CFArray?
```

## Parameters

- `collection`: The collection reference.
- `sortCallback`: The sorting callback function that defines the sort order.
- `refCon`: Pointer to client data define context for the callback.

## Return Value

An array of font descriptors matching the criteria of the collection sorted by the results of the sorting callback function.

## See Also

### Getting Font Descriptors

- [`CTFontCollectionCreateMatchingFontDescriptors(_:)`](ctfontcollectioncreatematchingfontdescriptors(__)~9a8efb.md) — Returns an array of font descriptors matching the collection.
- [`CTFontCollectionCreateMatchingFontDescriptorsWithOptions(_:_:)`](ctfontcollectioncreatematchingfontdescriptorswithoptions(____)~4a90f4.md) — Creates an array of font descriptors that match the specified collection.
- [`CTFontCollectionCreateMatchingFontDescriptorsForFamily(_:_:_:)`](ctfontcollectioncreatematchingfontdescriptorsforfamily(______)~9fff0d.md) — Retrieves an array of font descriptors that match the specified family, one descriptor for each style in the collection.
- [`CTFontCollectionSortDescriptorsCallback`](ctfontcollectionsortdescriptorscallback.md) — The collection sorting callback type.
