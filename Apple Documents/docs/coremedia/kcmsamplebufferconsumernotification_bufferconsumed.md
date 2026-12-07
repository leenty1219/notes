---
title: "kCMSampleBufferConsumerNotification_BufferConsumed"
path: /documentation/coremedia/kcmsamplebufferconsumernotification_bufferconsumed
url: https://developer.apple.com/documentation/coremedia/kcmsamplebufferconsumernotification_bufferconsumed
kind: var
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# kCMSampleBufferConsumerNotification_BufferConsumed

*Global Variable*

Optionally posted when a sample buffer is consumed.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
let kCMSampleBufferConsumerNotification_BufferConsumed: CFString
```

## Discussion

If a sample buffer has a value for the [`kCMSampleBufferAttachmentKey_PostNotificationWhenConsumed`](kcmsamplebufferattachmentkey_postnotificationwhenconsumed.md) attachment, an object that consumes the sample buffer should post this notification with itself as the notifying object and the attachment value as the `userInfo` dictionary.

## See Also

### Sample Buffer Notifications

- [`kCMSampleBufferNotification_DataBecameReady`](kcmsamplebuffernotification_databecameready.md) — Posted on a sample buffer by the [`CMSampleBufferSetDataReady(_:)`](cmsamplebuffersetdataready(__)~980357.md) function when the buffer becomes ready.
- [`kCMSampleBufferNotification_DataFailed`](kcmsamplebuffernotification_datafailed.md)
- [`kCMSampleBufferNotificationParameter_OSStatus`](kcmsamplebuffernotificationparameter_osstatus.md)
