---
title: "CTFontCollectionCopyExclusionDescriptors(_:)"
path: /documentation/coretext/ctfontcollectioncopyexclusiondescriptors(_:)
url: https://developer.apple.com/documentation/coretext/ctfontcollectioncopyexclusiondescriptors(_:)
kind: func
module: Core Text
platforms: "macOS 10.7+"
---

# CTFontCollectionCopyExclusionDescriptors(_:)

*Function*

Retrieves the array of descriptors to exclude from the match.

**Availability:** macOS 10.7+

```swift
func CTFontCollectionCopyExclusionDescriptors(_ collection: CTFontCollection) -> CFArray?
```

## Parameters

- `collection`: The font collection reference.

## Return Value

A retained reference to the array of descriptors for querying (matching) the system font database.

## See Also

### Excluding and Including Font Descriptors

- [`CTFontCollectionCopyQueryDescriptors(_:)`](ctfontcollectioncopyquerydescriptors(__)~e203cd.md) — Retrieves the array of descriptors for font matching.
- [`CTFontCollectionSetExclusionDescriptors(_:_:)`](ctfontcollectionsetexclusiondescriptors(____)~1cc026.md) — Replaces the array of descriptors to exclude from the match.
- [`CTFontCollectionSetQueryDescriptors(_:_:)`](ctfontcollectionsetquerydescriptors(____)~1fe34f.md) — Replaces the array of descriptors for font matching.
