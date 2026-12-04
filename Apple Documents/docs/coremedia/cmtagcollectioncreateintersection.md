---
title: "CMTagCollectionCreateIntersection"
path: /documentation/coremedia/cmtagcollectioncreateintersection
url: https://developer.apple.com/documentation/coremedia/cmtagcollectioncreateintersection
kind: func
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMTagCollectionCreateIntersection

*Function*

Creates a new tag collection containing only the tags from two existing collections which match.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
extern OSStatus CMTagCollectionCreateIntersection(CMTagCollectionRef tagCollection1, CMTagCollectionRef tagCollection2, CMTagCollectionRef*tagCollectionOut);
```

## Parameters

- `tagCollection1`: The first of the tag collections to intersect.
- `tagCollection2`: The second of the tag collections to intersect.
- `tagCollectionOut`: The output destination for the new tag collection.

## Return Value

Returns `0` on success and a value from Tag Collection Error Codes on failure.

## See Also

### Deriving New Collections

- [`CMTagCollectionCreateCopy`](cmtagcollectioncreatecopy.md) — Creates a copy of a tag collection.
- [`CMTagCollectionCreateMutableCopy`](cmtagcollectioncreatemutablecopy.md) — Creates a new mutable copy from an existing tag collection.
- [`CMTagCollectionCopyTagsOfCategories`](cmtagcollectioncopytagsofcategories.md) — Creates a new tag collection from an existing collection, copying all tags which match a list of categories.
- [`CMTagCollectionCreateUnion`](cmtagcollectioncreateunion.md) — Creates a new tag collection containing all tags from two collections without duplicates.
- [`CMTagCollectionCreateDifference`](cmtagcollectioncreatedifference.md) — Creates a new tag collection with the difference of two existing collections.
- [`CMTagCollectionCreateExclusiveOr`](cmtagcollectioncreateexclusiveor.md) — Creates a new tag collection from two existing tag collections, copying elements which are in one collection or the other, but not both.
