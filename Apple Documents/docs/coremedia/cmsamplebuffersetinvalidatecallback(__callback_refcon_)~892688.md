---
title: "CMSampleBufferSetInvalidateCallback(_:callback:refcon:)"
path: /documentation/coremedia/cmsamplebuffersetinvalidatecallback(_:callback:refcon:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffersetinvalidatecallback(_:callback:refcon:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferSetInvalidateCallback(_:callback:refcon:)

*Function*

Sets the sample buffer’s invalidation callback.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferSetInvalidateCallback(_ sbuf: CMSampleBuffer, callback invalidateCallback: CMSampleBufferInvalidateCallback, refcon invalidateRefCon: UInt64) -> OSStatus
```

## Parameters

- `sbuf`: The sample buffer being modified.
- `invalidateCallback`: Reference to a function to be called during `CMSampleBufferInvalidate`.
- `invalidateRefCon`: Reference constant to be passed to `invalidateCallback`.

## Return Value

A result code. See [Sample Buffer Error Codes](sample-buffer-errors.md).

## Discussion

A sample buffer can only have one invalidation callback. The invalidation callback *isn’t* called during ordinary sample buffer finalization.

## Topics

### Callbacks

- [`CMSampleBufferInvalidateCallback`](cmsamplebufferinvalidatecallback.md) — Client callback called by [`CMSampleBufferInvalidate(_:)`](cmsamplebufferinvalidate(__)~ef88ea.md).

## See Also

### Invalidating Sample Buffers

- [`CMSampleBufferSetInvalidateHandler(_:invalidateHandler:)`](cmsamplebuffersetinvalidatehandler(__invalidatehandler_)~17d594.md) — Sets the sample buffer’s invalidation handler.
- [`CMSampleBufferInvalidate(_:)`](cmsamplebufferinvalidate(__)~ef88ea.md) — Invalidates a sample buffer by calling its invalidation callback.
- [`CMSampleBufferIsValid(_:)`](cmsamplebufferisvalid(__)~8ce1c1.md) — Returns a Boolean value that indicates whether a sample buffer is valid.
