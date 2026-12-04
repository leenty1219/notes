---
title: "timecodeGenerator(_:transitionedTo:for:)"
path: /documentation/avfoundation/avcapturetimecodegeneratordelegate/timecodegenerator(_:transitionedto:for:)
url: https://developer.apple.com/documentation/avfoundation/avcapturetimecodegeneratordelegate/timecodegenerator(_:transitionedto:for:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# timecodeGenerator(_:transitionedTo:for:)

*Instance Method*

Notifies the delegate when the synchronization status of a timecode source changes.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
func timecodeGenerator(_ generator: AVCaptureTimecodeGenerator, transitionedTo synchronizationStatus: AVCaptureTimecodeGenerator.SynchronizationStatus, for source: AVCaptureTimecode.Source)
```

## Parameters

- `generator`: The [`AVCaptureTimecodeGenerator`](../avcapturetimecodegenerator.md) instance providing the status update.
- `synchronizationStatus`: The updated synchronization state.
- `source`: The internal or external source to which the generator synchronizes.

## See Also

### Responding to timecode events

- [`timecodeGenerator(_:didReceiveUpdate:from:)`](timecodegenerator(__didreceiveupdate_from_)~675794.md) — Notifies the delegate when new, unaligned timecodes are parsed from the specified source.
- [`timecodeGenerator(_:didUpdateAvailableSources:)`](timecodegenerator(__didupdateavailablesources_)~45cf00.md) — Notifies the delegate when the list of available timecode synchronization sources is updated.
- [`AVCaptureTimecodeGenerator.SynchronizationStatus`](../avcapturetimecodegenerator/synchronizationstatus.md) — Constants defining the synchronization status of a timecode generator .
