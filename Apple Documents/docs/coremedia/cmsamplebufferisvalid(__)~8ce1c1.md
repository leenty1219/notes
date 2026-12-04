---
title: "CMSampleBufferIsValid(_:)"
path: /documentation/coremedia/cmsamplebufferisvalid(_:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebufferisvalid(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferIsValid(_:)

*Function*

Returns a Boolean value that indicates whether a sample buffer is valid.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferIsValid(_ sbuf: CMSampleBuffer) -> Bool
```

## Parameters

- `sbuf`: The `CMSampleBuffer` being interrogated.

## Return Value

A Boolean indicating whether the sample buffer is still valid.

## Discussion

Returns false if `sbuf` is `NULL` or `CMSampleBufferInvalidate` was called, true otherwise. Doesn’t perform any kind of exhaustive validation of the sample buffer.

## See Also

### Invalidating Sample Buffers

- [`CMSampleBufferSetInvalidateHandler(_:invalidateHandler:)`](cmsamplebuffersetinvalidatehandler(__invalidatehandler_)~17d594.md) — Sets the sample buffer’s invalidation handler.
- [`CMSampleBufferInvalidate(_:)`](cmsamplebufferinvalidate(__)~ef88ea.md) — Invalidates a sample buffer by calling its invalidation callback.
- [`CMSampleBufferSetInvalidateCallback(_:callback:refcon:)`](cmsamplebuffersetinvalidatecallback(__callback_refcon_)~892688.md) — Sets the sample buffer’s invalidation callback.
