---
title: "timecodeGenerator(_:didUpdateAvailableSources:)"
path: /documentation/avfoundation/avcapturetimecodegeneratordelegate/timecodegenerator(_:didupdateavailablesources:)
url: https://developer.apple.com/documentation/avfoundation/avcapturetimecodegeneratordelegate/timecodegenerator(_:didupdateavailablesources:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# timecodeGenerator(_:didUpdateAvailableSources:)

*Instance Method*

Notifies the delegate when the list of available timecode synchronization sources is updated.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
func timecodeGenerator(_ generator: AVCaptureTimecodeGenerator, didUpdateAvailableSources availableSources: [AVCaptureTimecode.Source])
```

## Parameters

- `generator`: The [`AVCaptureTimecodeGenerator`](../avcapturetimecodegenerator.md) instance providing the source list update.
- `availableSources`: An array of [`AVCaptureTimecode.Source`](../avcapturetimecode/source.md) objects representing the available timecode synchronization sources.

## See Also

### Responding to timecode events

- [`timecodeGenerator(_:didReceiveUpdate:from:)`](timecodegenerator(__didreceiveupdate_from_)~675794.md) — Notifies the delegate when new, unaligned timecodes are parsed from the specified source.
- [`timecodeGenerator(_:transitionedTo:for:)`](timecodegenerator(__transitionedto_for_)~3d08db.md) — Notifies the delegate when the synchronization status of a timecode source changes.
- [`AVCaptureTimecodeGenerator.SynchronizationStatus`](../avcapturetimecodegenerator/synchronizationstatus.md) — Constants defining the synchronization status of a timecode generator .
