---
title: "AVCaptureTimecode.SourceType"
path: /documentation/avfoundation/avcapturetimecode/sourcetype-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcapturetimecode/sourcetype-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# AVCaptureTimecode.SourceType

*Enumeration*

Defines possible sources for generating timecode in using a timecode generator.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
enum SourceType
```

## Topics

### Source types

- [`AVCaptureTimecode.SourceType.external`](sourcetype-swift.enum/external.md) — Synchronizes timecode to an external timecode data stream. Ideal for professional audio and video synchronization with external quarter-frame MIDI or HID timecode hardware.
- [`AVCaptureTimecode.SourceType.frameCount`](sourcetype-swift.enum/framecount.md) — No internal or external source is adopted. Timecodes are zero-based, sequentially generated frame counts.
- [`AVCaptureTimecode.SourceType.realTimeClock`](sourcetype-swift.enum/realtimeclock.md) — Synchronizes timecode to the system clock for real-time applications. Useful for live events or scenarios requiring alignment with the actual time of day.

### Initializers

- [`init(rawValue:)`](sourcetype-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Timecode generation

- [`AVCaptureTimecodeGenerator`](../avcapturetimecodegenerator.md) — Generates and synchronizes timecode data from various sources for precise video and audio synchronization.
- [`AVCaptureTimecodeGeneratorDelegate`](../avcapturetimecodegeneratordelegate.md) — A protocol for receiving real-time timecode updates and error notifications from a timecode generator.
- [`AVCaptureTimecodeGenerator.SynchronizationStatus`](../avcapturetimecodegenerator/synchronizationstatus.md) — Constants defining the synchronization status of a timecode generator .
- [`AVCaptureTimecode.Source`](source.md) — Describes a timecode source that a timecode generator can synchronize to.
- [`AVCaptureTimecode`](../avcapturetimecode.md) — This structure represents a timecode, adhering to SMPTE standards, which define precise time information and associated timestamps for video or audio synchronization.
- [`advanced(_:by:)`](advanced(__by_)~0c2132.md) — Generates a new timecode by adding a specified number of frames to the given timecode, handling overflow for seconds, minutes, and hours.
- [`createMetadataSampleBuffer(from:associatedWithPresentationTimeStamp:)`](createmetadatasamplebuffer(from_associatedwithpresentationtimestamp_)~28f5c7.md) — Creates a sample buffer containing Timecode Media Description metadata for integration with a video track.
- [`createMetadataSampleBuffer(from:forDuration:)`](createmetadatasamplebuffer(from_forduration_)~e18609.md) — Creates a sample buffer containing Timecode Media Description metadata for a specified duration.
