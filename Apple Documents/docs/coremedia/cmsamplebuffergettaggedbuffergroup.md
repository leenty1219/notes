---
title: "CMSampleBufferGetTaggedBufferGroup"
path: /documentation/coremedia/cmsamplebuffergettaggedbuffergroup
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffergettaggedbuffergroup
kind: func
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMSampleBufferGetTaggedBufferGroup

*Function*

Gets the tagged buffer group of a sample buffer.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
extern CMTaggedBufferGroupRefCMSampleBufferGetTaggedBufferGroup(CMSampleBufferRef sbuf);
```

## Return Value

The sample buffer’s tagged buffer group, or `NULL` if the sample buffer doesn’t belong to a tagged buffer group.
