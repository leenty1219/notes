---
title: "CMTagCollectionRemoveTag"
path: /documentation/coremedia/cmtagcollectionremovetag
url: https://developer.apple.com/documentation/coremedia/cmtagcollectionremovetag
kind: func
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMTagCollectionRemoveTag

*Function*

Removes a specific tag from a collection.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
extern OSStatus CMTagCollectionRemoveTag(CMMutableTagCollectionRef tagCollection, CMTag tagToRemove);
```

## Parameters

- `tagCollection`: The collection to remove the tag from.
- `tagToRemove`: The tag to remove.

## Return Value

Returns `0` on success and a value from Tag Collection Error Codes on failure.

## See Also

### Modifying Collection Tags

- [`CMTagCollectionAddTag`](cmtagcollectionaddtag.md) — Adds a new tag to an existing collection.
- [`CMTagCollectionAddTagsFromArray`](cmtagcollectionaddtagsfromarray.md) — Adds the tags contained in a C-style array to a tag collection.
- [`CMTagCollectionAddTagsFromCollection`](cmtagcollectionaddtagsfromcollection.md) — Add the tags contained in one collection to another.
- [`CMTagCollectionRemoveAllTags`](cmtagcollectionremovealltags.md) — Removes all tags from a collection.
- [`CMTagCollectionRemoveAllTagsOfCategory`](cmtagcollectionremovealltagsofcategory.md) — Removes all tags of a given category from a collection.
