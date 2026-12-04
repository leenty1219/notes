---
title: "CTFontCollectionSetQueryDescriptors(_:_:)"
path: /documentation/coretext/ctfontcollectionsetquerydescriptors(_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcollectionsetquerydescriptors(_:_:)
kind: func
module: Core Text
platforms: "macOS 10.7+"
---

# CTFontCollectionSetQueryDescriptors(_:_:)

*Function*

Replaces the array of descriptors for font matching.

**Availability:** macOS 10.7+

```swift
func CTFontCollectionSetQueryDescriptors(_ collection: CTMutableFontCollection, _ descriptors: CFArray?)
```

## Parameters

- `collection`: The font collection reference.
- `descriptors`: An array of [`CTFontDescriptor`](ctfontdescriptor.md) objects. Passing in `NULL` represents an empty collection, which sets the matching descriptors to `NULL`.

## See Also

### Excluding and Including Font Descriptors

- [`CTFontCollectionCopyExclusionDescriptors(_:)`](ctfontcollectioncopyexclusiondescriptors(__)~1629a7.md) — Retrieves the array of descriptors to exclude from the match.
- [`CTFontCollectionCopyQueryDescriptors(_:)`](ctfontcollectioncopyquerydescriptors(__)~e203cd.md) — Retrieves the array of descriptors for font matching.
- [`CTFontCollectionSetExclusionDescriptors(_:_:)`](ctfontcollectionsetexclusiondescriptors(____)~1cc026.md) — Replaces the array of descriptors to exclude from the match.
