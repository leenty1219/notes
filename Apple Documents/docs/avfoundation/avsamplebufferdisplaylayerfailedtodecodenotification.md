---
title: "AVSampleBufferDisplayLayerFailedToDecodeNotification"
path: /documentation/avfoundation/avsamplebufferdisplaylayerfailedtodecodenotification
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferdisplaylayerfailedtodecodenotification
kind: var
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 10.2+, visionOS 1.0+"
---

# AVSampleBufferDisplayLayerFailedToDecodeNotification

*Global Variable*

A notification the system posts when a sample buffer display layer fails to decode.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 10.2+, visionOS 1.0+

```occ
extern NSString * const AVSampleBufferDisplayLayerFailedToDecodeNotification;
```

## Discussion

You can retrieve the error object from the user information dictionary by querying it for its [`AVSampleBufferDisplayLayerFailedToDecodeNotificationErrorKey`](avsamplebufferdisplaylayerfailedtodecodenotificationerrorkey.md) value.

## See Also

### Handling errors

- [`AVSampleBufferDisplayLayerFailedToDecodeNotificationErrorKey`](avsamplebufferdisplaylayerfailedtodecodenotificationerrorkey.md) — The key for the corresponding error.
