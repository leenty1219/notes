---
title: "stream"
path: /documentation/coreaudio/catapdescription/stream-u4ff
url: https://developer.apple.com/documentation/coreaudio/catapdescription/stream-u4ff
kind: property
module: Core Audio
platforms: "Mac Catalyst 15.0+, macOS 12.0+"
---

# stream

*Instance Property*

**Availability:** Mac Catalyst 15.0+, macOS 12.0+

```occ
@property (atomic, copy, nullable) NSNumber * stream;
```

## Discussion

An optional NSNumber that will have a value if this tap taps a specific device stream. The value represents the index of the hardware stream.
