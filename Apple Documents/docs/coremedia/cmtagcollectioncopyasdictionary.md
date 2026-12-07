---
title: "CMTagCollectionCopyAsDictionary"
path: /documentation/coremedia/cmtagcollectioncopyasdictionary
url: https://developer.apple.com/documentation/coremedia/cmtagcollectioncopyasdictionary
kind: func
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMTagCollectionCopyAsDictionary

*Function*

Creates a new Core Foundation dictionary from a tag collection.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
extern CFDictionaryRefCMTagCollectionCopyAsDictionary(CMTagCollectionRef tagCollection, CFAllocatorRef allocator);
```

## Parameters

- `tagCollection`: The tag collection to copy to the dictionary result.
- `allocator`: The allocator to use for the new dictionary. Pass `kCFAllocatorDefault` to use the default global allocator.

## Discussion

Convert dictionaries created by this function back to tag collections with [`CMTagCollectionCreateFromDictionary`](cmtagcollectioncreatefromdictionary.md).

## See Also

### Converting to Other Types

- [`CMTagCollectionCopyAsData`](cmtagcollectioncopyasdata.md) — Creates a new Core Foundation data instance from a tag collection.
