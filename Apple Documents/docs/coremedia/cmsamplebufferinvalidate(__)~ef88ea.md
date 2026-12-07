---
title: "CMSampleBufferInvalidate(_:)"
path: /documentation/coremedia/cmsamplebufferinvalidate(_:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebufferinvalidate(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferInvalidate(_:)

*Function*

Invalidates a sample buffer by calling its invalidation callback.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferInvalidate(_ sbuf: CMSampleBuffer) -> OSStatus
```

## Parameters

- `sbuf`: The sample buffer to invalidate.

## Return Value

A result code. See [Sample Buffer Error Codes](sample-buffer-errors.md).

## Discussion

An invalid sample buffer can’t be used — all accessors will return [`kCMSampleBufferError_Invalidated`](kcmsamplebuffererror_invalidated.md).

> **Important**
>
>  You shouldn’t invalidate a sample buffer that another module may be accessing concurrently.

## See Also

### Invalidating Sample Buffers

- [`CMSampleBufferSetInvalidateHandler(_:invalidateHandler:)`](cmsamplebuffersetinvalidatehandler(__invalidatehandler_)~17d594.md) — Sets the sample buffer’s invalidation handler.
- [`CMSampleBufferIsValid(_:)`](cmsamplebufferisvalid(__)~8ce1c1.md) — Returns a Boolean value that indicates whether a sample buffer is valid.
- [`CMSampleBufferSetInvalidateCallback(_:callback:refcon:)`](cmsamplebuffersetinvalidatecallback(__callback_refcon_)~892688.md) — Sets the sample buffer’s invalidation callback.
