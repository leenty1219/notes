---
title: "AVCaptureTimecodeGeneratorDelegate"
path: /documentation/avfoundation/avcapturetimecodegeneratordelegate
url: https://developer.apple.com/documentation/avfoundation/avcapturetimecodegeneratordelegate
kind: protocol
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# AVCaptureTimecodeGeneratorDelegate

*Protocol*

A protocol for receiving real-time timecode updates and error notifications from a timecode generator.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
protocol AVCaptureTimecodeGeneratorDelegate : NSObjectProtocol
```

## Topics

### Responding to timecode events

- [`timecodeGenerator(_:didReceiveUpdate:from:)`](avcapturetimecodegeneratordelegate/timecodegenerator(__didreceiveupdate_from_)~675794.md) — Notifies the delegate when new, unaligned timecodes are parsed from the specified source.
- [`timecodeGenerator(_:didUpdateAvailableSources:)`](avcapturetimecodegeneratordelegate/timecodegenerator(__didupdateavailablesources_)~45cf00.md) — Notifies the delegate when the list of available timecode synchronization sources is updated.
- [`timecodeGenerator(_:transitionedTo:for:)`](avcapturetimecodegeneratordelegate/timecodegenerator(__transitionedto_for_)~3d08db.md) — Notifies the delegate when the synchronization status of a timecode source changes.
- [`AVCaptureTimecodeGenerator.SynchronizationStatus`](avcapturetimecodegenerator/synchronizationstatus.md) — Constants defining the synchronization status of a timecode generator .

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Timecode generation

- [`AVCaptureTimecodeGenerator`](avcapturetimecodegenerator.md) — Generates and synchronizes timecode data from various sources for precise video and audio synchronization.
- [`AVCaptureTimecodeGenerator.SynchronizationStatus`](avcapturetimecodegenerator/synchronizationstatus.md) — Constants defining the synchronization status of a timecode generator .
- [`AVCaptureTimecode.Source`](avcapturetimecode/source.md) — Describes a timecode source that a timecode generator can synchronize to.
- [`AVCaptureTimecode.SourceType`](avcapturetimecode/sourcetype-swift.enum.md) — Defines possible sources for generating timecode in using a timecode generator.
- [`AVCaptureTimecode`](avcapturetimecode.md) — This structure represents a timecode, adhering to SMPTE standards, which define precise time information and associated timestamps for video or audio synchronization.
- [`advanced(_:by:)`](avcapturetimecode/advanced(__by_)~0c2132.md) — Generates a new timecode by adding a specified number of frames to the given timecode, handling overflow for seconds, minutes, and hours.
- [`createMetadataSampleBuffer(from:associatedWithPresentationTimeStamp:)`](avcapturetimecode/createmetadatasamplebuffer(from_associatedwithpresentationtimestamp_)~28f5c7.md) — Creates a sample buffer containing Timecode Media Description metadata for integration with a video track.
- [`createMetadataSampleBuffer(from:forDuration:)`](avcapturetimecode/createmetadatasamplebuffer(from_forduration_)~e18609.md) — Creates a sample buffer containing Timecode Media Description metadata for a specified duration.
