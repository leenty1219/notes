---
title: "CTFontCollectionCopyQueryDescriptors(_:)"
path: /documentation/coretext/ctfontcollectioncopyquerydescriptors(_:)
url: https://developer.apple.com/documentation/coretext/ctfontcollectioncopyquerydescriptors(_:)
kind: func
module: Core Text
platforms: "macOS 10.7+"
---

# CTFontCollectionCopyQueryDescriptors(_:)

*Function*

Retrieves the array of descriptors for font matching.

**Availability:** macOS 10.7+

```swift
func CTFontCollectionCopyQueryDescriptors(_ collection: CTFontCollection) -> CFArray?
```

## Parameters

- `collection`: The font collection reference.

## Return Value

A retained reference to the array of descriptors for querying (matching) the system font database. The return value is undefined if you create the collection with [`CTFontCollectionCreateFromAvailableFonts(_:)`](ctfontcollectioncreatefromavailablefonts(__)~f03fac.md).

## See Also

### Excluding and Including Font Descriptors

- [`CTFontCollectionCopyExclusionDescriptors(_:)`](ctfontcollectioncopyexclusiondescriptors(__)~1629a7.md) — Retrieves the array of descriptors to exclude from the match.
- [`CTFontCollectionSetExclusionDescriptors(_:_:)`](ctfontcollectionsetexclusiondescriptors(____)~1cc026.md) — Replaces the array of descriptors to exclude from the match.
- [`CTFontCollectionSetQueryDescriptors(_:_:)`](ctfontcollectionsetquerydescriptors(____)~1fe34f.md) — Replaces the array of descriptors for font matching.
