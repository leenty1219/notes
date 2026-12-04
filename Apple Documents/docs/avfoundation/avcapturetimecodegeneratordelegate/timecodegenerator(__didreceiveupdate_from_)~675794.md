---
title: "timecodeGenerator(_:didReceiveUpdate:from:)"
path: /documentation/avfoundation/avcapturetimecodegeneratordelegate/timecodegenerator(_:didreceiveupdate:from:)
url: https://developer.apple.com/documentation/avfoundation/avcapturetimecodegeneratordelegate/timecodegenerator(_:didreceiveupdate:from:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# timecodeGenerator(_:didReceiveUpdate:from:)

*Instance Method*

Notifies the delegate when new, unaligned timecodes are parsed from the specified source.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
func timecodeGenerator(_ generator: AVCaptureTimecodeGenerator, didReceiveUpdate timecode: AVCaptureTimecode, from source: AVCaptureTimecode.Source)
```

## Parameters

- `generator`: The timecode generator providing the update.
- `timecode`: The updated timecode data.
- `source`: The source from which the timecode was received.

## See Also

### Responding to timecode events

- [`timecodeGenerator(_:didUpdateAvailableSources:)`](timecodegenerator(__didupdateavailablesources_)~45cf00.md) — Notifies the delegate when the list of available timecode synchronization sources is updated.
- [`timecodeGenerator(_:transitionedTo:for:)`](timecodegenerator(__transitionedto_for_)~3d08db.md) — Notifies the delegate when the synchronization status of a timecode source changes.
- [`AVCaptureTimecodeGenerator.SynchronizationStatus`](../avcapturetimecodegenerator/synchronizationstatus.md) — Constants defining the synchronization status of a timecode generator .
