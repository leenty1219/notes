---
title: "CTFontCollectionSetExclusionDescriptors(_:_:)"
path: /documentation/coretext/ctfontcollectionsetexclusiondescriptors(_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcollectionsetexclusiondescriptors(_:_:)
kind: func
module: Core Text
platforms: "macOS 10.7+"
---

# CTFontCollectionSetExclusionDescriptors(_:_:)

*Function*

Replaces the array of descriptors to exclude from the match.

**Availability:** macOS 10.7+

```swift
func CTFontCollectionSetExclusionDescriptors(_ collection: CTMutableFontCollection, _ descriptors: CFArray?)
```

## Parameters

- `collection`: The font collection reference.
- `descriptors`: An array of [`CTFontDescriptor`](ctfontdescriptor.md) objects. This parameter can be `NULL`.

## See Also

### Excluding and Including Font Descriptors

- [`CTFontCollectionCopyExclusionDescriptors(_:)`](ctfontcollectioncopyexclusiondescriptors(__)~1629a7.md) — Retrieves the array of descriptors to exclude from the match.
- [`CTFontCollectionCopyQueryDescriptors(_:)`](ctfontcollectioncopyquerydescriptors(__)~e203cd.md) — Retrieves the array of descriptors for font matching.
- [`CTFontCollectionSetQueryDescriptors(_:_:)`](ctfontcollectionsetquerydescriptors(____)~1fe34f.md) — Replaces the array of descriptors for font matching.
