---
title: "broadcastVideoOutput(_:didDropVideoFrameWithPresentationTimeStamp:from:)"
path: /documentation/avfoundation/avcapturebroadcastvideooutputdelegate/broadcastvideooutput(_:diddropvideoframewithpresentationtimestamp:from:)
url: https://developer.apple.com/documentation/avfoundation/avcapturebroadcastvideooutputdelegate/broadcastvideooutput(_:diddropvideoframewithpresentationtimestamp:from:)
kind: method
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# broadcastVideoOutput(_:didDropVideoFrameWithPresentationTimeStamp:from:)

*Instance Method*

Called when a video frame is dropped during broadcast video output processing.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
optional func broadcastVideoOutput(_ output: AVCaptureBroadcastVideoOutput, didDropVideoFrameWithPresentationTimeStamp presentationTimeStamp: CMTime, from connection: AVCaptureConnection)
```

## Parameters

- `output`: The [`AVCaptureBroadcastVideoOutput`](../avcapturebroadcastvideooutput.md) instance that dropped the video frame.
- `presentationTimeStamp`: The presentation timestamp (PTS) of the dropped video frame.
- `connection`: The [`AVCaptureConnection`](../avcaptureconnection.md) associated with the dropped video frame.

## Discussion

This method is called whenever the broadcast video output system needs to drop a video frame due to performance constraints, destination issues, buffer overruns, or encoding failures.
