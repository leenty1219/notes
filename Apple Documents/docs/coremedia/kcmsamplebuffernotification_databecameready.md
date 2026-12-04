---
title: "kCMSampleBufferNotification_DataBecameReady"
path: /documentation/coremedia/kcmsamplebuffernotification_databecameready
url: https://developer.apple.com/documentation/coremedia/kcmsamplebuffernotification_databecameready
kind: var
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# kCMSampleBufferNotification_DataBecameReady

*Global Variable*

Posted on a sample buffer by the [`CMSampleBufferSetDataReady(_:)`](cmsamplebuffersetdataready(__)~980357.md) function when the buffer becomes ready.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
let kCMSampleBufferNotification_DataBecameReady: CFString
```

## See Also

### Sample Buffer Notifications

- [`kCMSampleBufferNotification_DataFailed`](kcmsamplebuffernotification_datafailed.md)
- [`kCMSampleBufferNotificationParameter_OSStatus`](kcmsamplebuffernotificationparameter_osstatus.md)
- [`kCMSampleBufferConsumerNotification_BufferConsumed`](kcmsamplebufferconsumernotification_bufferconsumed.md) — Optionally posted when a sample buffer is consumed.
