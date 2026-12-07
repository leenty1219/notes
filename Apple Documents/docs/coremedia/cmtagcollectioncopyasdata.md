---
title: "CMTagCollectionCopyAsData"
path: /documentation/coremedia/cmtagcollectioncopyasdata
url: https://developer.apple.com/documentation/coremedia/cmtagcollectioncopyasdata
kind: func
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMTagCollectionCopyAsData

*Function*

Creates a new Core Foundation data instance from a tag collection.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
extern CFDataRefCMTagCollectionCopyAsData(CMTagCollectionRef tagCollection, CFAllocatorRef allocator);
```

## Parameters

- `tagCollection`: The tag collection to convert to data.
- `allocator`: The allocator to use for the new data instance. Pass `kCFAllocatorDefault` to use the default global allocator.

## Discussion

Convert data instances created by this function back to tag collections with [`CMTagCollectionCreateFromData`](cmtagcollectioncreatefromdata.md).

## See Also

### Converting to Other Types

- [`CMTagCollectionCopyAsDictionary`](cmtagcollectioncopyasdictionary.md) — Creates a new Core Foundation dictionary from a tag collection.
