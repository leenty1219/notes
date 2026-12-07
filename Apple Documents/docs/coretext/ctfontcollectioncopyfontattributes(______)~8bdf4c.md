---
title: "CTFontCollectionCopyFontAttributes(_:_:_:)"
path: /documentation/coretext/ctfontcollectioncopyfontattributes(_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcollectioncopyfontattributes(_:_:_:)
kind: func
module: Core Text
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 10.7+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# CTFontCollectionCopyFontAttributes(_:_:_:)

*Function*

Retrieves an array of dictionaries containing font descriptor attribute values.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 10.7+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func CTFontCollectionCopyFontAttributes(_ collection: CTFontCollection, _ attributeNames: CFSet, _ options: CTFontCollectionCopyOptions) -> CFArray
```

## Parameters

- `collection`: The font collection reference.
- `attributeNames`: The attributes to retrieve for each descriptor in the collection.
- `options`: Options to alter the return value. With [`kCTFontCollectionCopyDefaultOptions`](ctfontcollectioncopyoptions/kctfontcollectioncopydefaultoptions.md), the values appear in the same order as the results from [`CTFontCollectionCreateMatchingFontDescriptors(_:)`](ctfontcollectioncreatematchingfontdescriptors(__)~9a8efb.md). Setting [`unique`](ctfontcollectioncopyoptions/unique.md) removes duplicate values. Setting [`standardSort`](ctfontcollectioncopyoptions/standardsort.md) sorts the values in standard UI order.

## Return Value

An array that contains one [`CFDictionary`](../corefoundation/cfdictionary.md) value for each descriptor mapping the specified attribute names.

## See Also

### Get Font Descriptor Attributes

- [`CTFontCollectionCopyFontAttribute(_:_:_:)`](ctfontcollectioncopyfontattribute(______)~46cda1.md) — Retrieves an array of font descriptor attribute values.
