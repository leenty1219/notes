---
title: "CMTaggedBufferGroupGetCMSampleBufferForTag"
path: /documentation/coremedia/cmtaggedbuffergroupgetcmsamplebufferfortag
url: https://developer.apple.com/documentation/coremedia/cmtaggedbuffergroupgetcmsamplebufferfortag
kind: func
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMTaggedBufferGroupGetCMSampleBufferForTag

*Function*

Gets the single sample buffer in a group which contains a given tag, if present.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
extern CMSampleBufferRefCMTaggedBufferGroupGetCMSampleBufferForTag(CMTaggedBufferGroupRef group, CMTag tag, CFIndex *indexOut);
```

## Parameters

- `group`: The tagged buffer group to inspect.
- `tag`: The tag to match in the buffer group.
- `indexOut`: A pointer to the index of the retrieved sample buffer. The value of indexOut is `NULL` when the function returns `NULL`.

## Return Value

Returns the unique sample buffer associated with tag, or `NULL` if there were multiple sample buffers or no sample buffer could be found.

## See Also

### Accessing Sample Buffers

- [`CMTaggedBufferGroupGetCMSampleBufferAtIndex`](cmtaggedbuffergroupgetcmsamplebufferatindex.md) — Gets the sample buffer at a given index in the buffer group.
- [`CMTaggedBufferGroupGetCMSampleBufferForTagCollection`](cmtaggedbuffergroupgetcmsamplebufferfortagcollection.md) — Gets the single sample buffer in a group which contains a given tag collection, if present.
