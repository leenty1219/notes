---
title: "CMTaggedBufferGroupGetTypeID"
path: /documentation/coremedia/cmtaggedbuffergroupgettypeid
url: https://developer.apple.com/documentation/coremedia/cmtaggedbuffergroupgettypeid
kind: func
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMTaggedBufferGroupGetTypeID

*Function*

Gets the internal type ID for a tagged buffer group.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
extern CFTypeID CMTaggedBufferGroupGetTypeID();
```

## See Also

### Inspecting Tagged Buffer Groups

- [`CMTaggedBufferGroupGetCount`](cmtaggedbuffergroupgetcount.md) — Gets the number of buffers contained within a tagged buffer group.
- [`CMTaggedBufferGroupGetNumberOfMatchesForTagCollection`](cmtaggedbuffergroupgetnumberofmatchesfortagcollection.md) — Gets the number of buffers in the group associated with a given tag collection.
- [`CMTaggedBufferGroupGetTagCollectionAtIndex`](cmtaggedbuffergroupgettagcollectionatindex.md) — Gets the collection of tags for a buffer at a given index in the group.
