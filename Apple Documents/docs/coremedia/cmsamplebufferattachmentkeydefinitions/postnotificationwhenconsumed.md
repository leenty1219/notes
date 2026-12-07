---
title: "postNotificationWhenConsumed"
path: /documentation/coremedia/cmsamplebufferattachmentkeydefinitions/postnotificationwhenconsumed
url: https://developer.apple.com/documentation/coremedia/cmsamplebufferattachmentkeydefinitions/postnotificationwhenconsumed
kind: property
module: Core Media
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# postNotificationWhenConsumed

*Type Property*

Indicates that decode pipelines should post a notification when consuming the sample buffer.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
static let postNotificationWhenConsumed: CVAttachmentKeyDefinition<CMSampleBufferAttachmentKeyDefinitions.ShouldPropagate, CMCustomNotificationInfo>
```

## Discussion

This attachment is used at run time to request that a decode pipeline post [`kCMSampleBufferConsumerNotification_BufferConsumed`](../kcmsamplebufferconsumernotification_bufferconsumed.md) notification when this sample buffer is consumed. The value for this key is used as the userInfo dictionary in the notification.
