---
title: "CVBufferRetain"
path: /documentation/corevideo/cvbufferretain
url: https://developer.apple.com/documentation/corevideo/cvbufferretain
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVBufferRetain

*Function*

Retains a Core Video buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
extern CVBufferRefCVBufferRetain(CVBufferRef buffer);
```

## Parameters

- `buffer`: The Core Video buffer that you want to retain.

## Return Value

For convenience, the same Core Video buffer you wanted to retain.

## Discussion

Like [`CFRetain`](../corefoundation/cfretain.md), this function increments the retain count of a Core Video buffer. However, unlike [`CFRetain`](../corefoundation/cfretain.md), this function is `NULL` safe.

## See Also

### Retaining and releasing buffers

- [`CVBufferRelease`](cvbufferrelease.md) — Releases a Core Video buffer.
