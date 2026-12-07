---
title: "CMTaggedBufferGroupGetCMSampleBufferForTagCollection"
path: /documentation/coremedia/cmtaggedbuffergroupgetcmsamplebufferfortagcollection
url: https://developer.apple.com/documentation/coremedia/cmtaggedbuffergroupgetcmsamplebufferfortagcollection
kind: func
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMTaggedBufferGroupGetCMSampleBufferForTagCollection

*Function*

Gets the single sample buffer in a group which contains a given tag collection, if present.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
extern CMSampleBufferRefCMTaggedBufferGroupGetCMSampleBufferForTagCollection(CMTaggedBufferGroupRef group, CMTagCollectionRef tagCollection, CFIndex *indexOut);
```

## Parameters

- `group`: The tagged buffer group to inspect.
- `tagCollection`: The tag collection to match in the buffer group.
- `indexOut`: A pointer to the index of the retrieved sample buffer. The value of indexOut is `NULL` when the function returns `NULL`.

## Return Value

Returns the unique sample buffer associated with `tagCollection`, or `NULL` if there were multiple sample buffers or no sample buffer could be found.

## See Also

### Accessing Sample Buffers

- [`CMTaggedBufferGroupGetCMSampleBufferAtIndex`](cmtaggedbuffergroupgetcmsamplebufferatindex.md) — Gets the sample buffer at a given index in the buffer group.
- [`CMTaggedBufferGroupGetCMSampleBufferForTag`](cmtaggedbuffergroupgetcmsamplebufferfortag.md) — Gets the single sample buffer in a group which contains a given tag, if present.
