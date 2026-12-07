---
title: "AVCaptureOutput.DataDroppedReason.none"
path: /documentation/avfoundation/avcaptureoutput/datadroppedreason/none
url: https://developer.apple.com/documentation/avfoundation/avcaptureoutput/datadroppedreason/none
kind: case
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+, visionOS 1.0+"
---

# AVCaptureOutput.DataDroppedReason.none

*Case*

The system didn’t drop data.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+, visionOS 1.0+

```swift
case none
```

## See Also

### Reasons

- [`AVCaptureOutput.DataDroppedReason.lateData`](latedata.md) — The system dropped data because you’ve configured capture output to drop data when delegate queue is in a blocked state, and there’s data to deliver.
- [`AVCaptureOutput.DataDroppedReason.outOfBuffers`](outofbuffers.md) — The system dropped data because the capture output exhausted its internal pool of memory buffers.
- [`AVCaptureOutput.DataDroppedReason.discontinuity`](discontinuity.md) — The system dropped data because the device providing data experienced a discontinuity, and the output lost an unknown number of data objects.
