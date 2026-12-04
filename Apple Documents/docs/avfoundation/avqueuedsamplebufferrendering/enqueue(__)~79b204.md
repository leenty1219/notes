---
title: "enqueue(_:)"
path: /documentation/avfoundation/avqueuedsamplebufferrendering/enqueue(_:)
url: https://developer.apple.com/documentation/avfoundation/avqueuedsamplebufferrendering/enqueue(_:)
kind: method
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)"
---

# enqueue(_:)

*Instance Method*

Sends a sample buffer to the queue for rendering.

**Availability:** iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)

```swift
func enqueue(_ sampleBuffer: CMSampleBuffer)
```

## Parameters

- `sampleBuffer`: The sample buffer to be enqueued.

## Discussion

For video data, the sample buffer is processed according to the attachments it contains. If it has a true value for its [`kCMSampleAttachmentKey_DoNotDisplay`](../../coremedia/kcmsampleattachmentkey_donotdisplay.md) attachment, the frame is decoded but not displayed. If it has a `true` value for its [`kCMSampleAttachmentKey_DisplayImmediately`](../../coremedia/kcmsampleattachmentkey_displayimmediately.md) attachment, the frame is displayed as soon as possible, regardless of its presentation timestamp. Otherwise, the frame is displayed according to its presentation timestamp, relative to the timebase.

To schedule the removal of previous images at a specific timestamp, enqueue a marker sample buffer that doesn’t contain any samples, with the [`kCMSampleBufferAttachmentKey_EmptyMedia`](../../coremedia/kcmsamplebufferattachmentkey_emptymedia.md) attachment set to [`kCFBooleanTrue`](../../corefoundation/kcfbooleantrue.md).

> **Important**
>
>  Attachments with the `kCMSampleAttachmentKey_` prefix must be set using [`CMSampleBufferGetSampleAttachmentsArray(_:createIfNecessary:)`](../../coremedia/cmsamplebuffergetsampleattachmentsarray(__createifnecessary_)~7c4ff4.md) and [`CFDictionarySetValue(_:_:_:)`](../../corefoundation/cfdictionarysetvalue(______)~751842.md).  Attachments with the `kCMSampleBufferAttachmentKey_` prefix must be set via [`CMSetAttachment(_:key:value:attachmentMode:)`](../../coremedia/cmsetattachment(__key_value_attachmentmode_)~360687.md).

## See Also

### Requesting media

- [`isReadyForMoreMediaData`](isreadyformoremediadata.md) — A Boolean value that indicates whether the receiver is able to accept more sample buffers. *(deprecated)*
- [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) — Tells the target to invoke a client-supplied block in order to gather sample buffers for playback. *(deprecated)*
- [`stopRequestingMediaData()`](stoprequestingmediadata().md) — Cancels any current [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) call. *(deprecated)*
