---
title: "CMSampleBufferSetInvalidateHandler(_:invalidateHandler:)"
path: /documentation/coremedia/cmsamplebuffersetinvalidatehandler(_:invalidatehandler:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffersetinvalidatehandler(_:invalidatehandler:)
kind: func
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferSetInvalidateHandler(_:invalidateHandler:)

*Function*

Sets the sample buffer’s invalidation handler.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferSetInvalidateHandler(_ sbuf: CMSampleBuffer, invalidateHandler: @escaping CMSampleBufferInvalidateHandler) -> OSStatus
```

## Parameters

- `sbuf`: The `CMSampleBuffer` being modified.
- `invalidateHandler`: Block to be called during `CMSampleBufferInvalidate`.

## Discussion

A sample buffer can only have one invalidation callback. The invalidation callback isn’t called during ordinary sample buffer finalization.

## Topics

### Handlers

- [`CMSampleBufferInvalidateHandler`](cmsamplebufferinvalidatehandler.md) — Client callback called by [`CMSampleBufferInvalidate(_:)`](cmsamplebufferinvalidate(__)~ef88ea.md).

## See Also

### Invalidating Sample Buffers

- [`CMSampleBufferInvalidate(_:)`](cmsamplebufferinvalidate(__)~ef88ea.md) — Invalidates a sample buffer by calling its invalidation callback.
- [`CMSampleBufferIsValid(_:)`](cmsamplebufferisvalid(__)~8ce1c1.md) — Returns a Boolean value that indicates whether a sample buffer is valid.
- [`CMSampleBufferSetInvalidateCallback(_:callback:refcon:)`](cmsamplebuffersetinvalidatecallback(__callback_refcon_)~892688.md) — Sets the sample buffer’s invalidation callback.
