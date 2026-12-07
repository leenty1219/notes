---
title: "CTFontCollectionSortDescriptorsCallback"
path: /documentation/coretext/ctfontcollectionsortdescriptorscallback
url: https://developer.apple.com/documentation/coretext/ctfontcollectionsortdescriptorscallback
kind: typealias
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFontCollectionSortDescriptorsCallback

*Type Alias*

The collection sorting callback type.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CTFontCollectionSortDescriptorsCallback = (CTFontDescriptor, CTFontDescriptor, UnsafeMutableRawPointer) -> CFComparisonResult
```

## Parameters

- `first`: The first descriptor.
- `second`: The second descriptor.
- `refCon`: A pointer to contextual data from the client.

## Return Value

The matching font descriptors of a collection in sorted order.

## See Also

### Getting Font Descriptors

- [`CTFontCollectionCreateMatchingFontDescriptors(_:)`](ctfontcollectioncreatematchingfontdescriptors(__)~9a8efb.md) — Returns an array of font descriptors matching the collection.
- [`CTFontCollectionCreateMatchingFontDescriptorsWithOptions(_:_:)`](ctfontcollectioncreatematchingfontdescriptorswithoptions(____)~4a90f4.md) — Creates an array of font descriptors that match the specified collection.
- [`CTFontCollectionCreateMatchingFontDescriptorsSortedWithCallback(_:_:_:)`](ctfontcollectioncreatematchingfontdescriptorssortedwithcallback(______)~95fe03.md) — Returns the array of matching font descriptors sorted with the callback function.
- [`CTFontCollectionCreateMatchingFontDescriptorsForFamily(_:_:_:)`](ctfontcollectioncreatematchingfontdescriptorsforfamily(______)~9fff0d.md) — Retrieves an array of font descriptors that match the specified family, one descriptor for each style in the collection.
