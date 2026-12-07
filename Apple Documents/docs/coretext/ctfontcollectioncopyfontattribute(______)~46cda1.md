---
title: "CTFontCollectionCopyFontAttribute(_:_:_:)"
path: /documentation/coretext/ctfontcollectioncopyfontattribute(_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcollectioncopyfontattribute(_:_:_:)
kind: func
module: Core Text
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 10.7+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# CTFontCollectionCopyFontAttribute(_:_:_:)

*Function*

Retrieves an array of font descriptor attribute values.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 10.7+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func CTFontCollectionCopyFontAttribute(_ collection: CTFontCollection, _ attributeName: CFString, _ options: CTFontCollectionCopyOptions) -> CFArray
```

## Parameters

- `collection`: The font collection reference.
- `attributeName`: The attribute to retrieve for each descriptor in the collection.
- `options`: Options to alter the return value. With [`kCTFontCollectionCopyDefaultOptions`](ctfontcollectioncopyoptions/kctfontcollectioncopydefaultoptions.md), the values appear in the same order as the results from [`CTFontCollectionCreateMatchingFontDescriptors(_:)`](ctfontcollectioncreatematchingfontdescriptors(__)~9a8efb.md), and `NULL` values transform to [`kCFNull`](../corefoundation/kcfnull.md). Setting [`unique`](ctfontcollectioncopyoptions/unique.md) removes duplicate values. Setting [`standardSort`](ctfontcollectioncopyoptions/standardsort.md) sorts the values in standard UI order.

## Return Value

An array that contains one value for each descriptor.

## See Also

### Get Font Descriptor Attributes

- [`CTFontCollectionCopyFontAttributes(_:_:_:)`](ctfontcollectioncopyfontattributes(______)~8bdf4c.md) — Retrieves an array of dictionaries containing font descriptor attribute values.
