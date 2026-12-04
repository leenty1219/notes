---
title: "kCMSampleBufferConduitNotificationParameter_ResumeTag"
path: /documentation/coremedia/kcmsamplebufferconduitnotificationparameter_resumetag
url: https://developer.apple.com/documentation/coremedia/kcmsamplebufferconduitnotificationparameter_resumetag
kind: var
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# kCMSampleBufferConduitNotificationParameter_ResumeTag

*Global Variable*

Specifies a tag to be attached to the first sample buffer following a discontinuity (type `CFNumber`).

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
let kCMSampleBufferConduitNotificationParameter_ResumeTag: CFString
```

## Discussion

A conduit of sample buffers posts the [`kCMSampleBufferConduitNotification_InhibitOutputUntil`](kcmsamplebufferconduitnotification_inhibitoutputuntil.md) notification when a discontinuity in decoding occurs. The value for this key will be attached to the first sample buffer following the discontinuity using the [`kCMSampleBufferAttachmentKey_ResumeOutput`](kcmsamplebufferattachmentkey_resumeoutput.md) attachment, indicating that clients should resume output.

## See Also

### Sample Buffer Conduit Notifications

- [`kCMSampleBufferConduitNotification_ResetOutput`](kcmsamplebufferconduitnotification_resetoutput.md) — Posted on a conduit of sample buffers to request invalidation of pending output data.
- [`kCMSampleBufferConduitNotification_InhibitOutputUntil`](kcmsamplebufferconduitnotification_inhibitoutputuntil.md) — Posted on a conduit of sample buffers to announce a coming discontinuity.
- [`kCMSampleBufferConduitNotification_UpcomingOutputPTSRangeChanged`](kcmsamplebufferconduitnotification_upcomingoutputptsrangechanged.md) — Posted on a conduit of video sample buffers to report information about the range of upcoming output presentation timestamps.
- [`kCMSampleBufferConduitNotificationParameter_UpcomingOutputPTSRangeMayOverlapQueuedOutputPTSRange`](kcmsamplebufferconduitnotificationparameter_upcomingoutputptsrangemayoverlapqueuedoutputptsrange.md) — Indicates that the presentation timestamps of upcoming output samples may overlap those of samples queued for output (type `CFBoolean`).
- [`kCMSampleBufferConduitNotificationParameter_MinUpcomingOutputPTS`](kcmsamplebufferconduitnotificationparameter_minupcomingoutputpts.md) — Specifies the minimum presentation timestamp of upcoming output samples (type `CFDictionary`).
- [`kCMSampleBufferConduitNotificationParameter_MaxUpcomingOutputPTS`](kcmsamplebufferconduitnotificationparameter_maxupcomingoutputpts.md) — Specifies the maximum presentation timestamp of upcoming output samples (type `CFDictionary`).
