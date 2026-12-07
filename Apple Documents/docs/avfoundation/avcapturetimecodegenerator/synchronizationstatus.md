---
title: "AVCaptureTimecodeGenerator.SynchronizationStatus"
path: /documentation/avfoundation/avcapturetimecodegenerator/synchronizationstatus
url: https://developer.apple.com/documentation/avfoundation/avcapturetimecodegenerator/synchronizationstatus
kind: enum
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# AVCaptureTimecodeGenerator.SynchronizationStatus

*Enumeration*

Constants defining the synchronization status of a timecode generator .

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
enum SynchronizationStatus
```

## Topics

### Status values

- [`AVCaptureTimecodeGenerator.SynchronizationStatus.notRequired`](synchronizationstatus/notrequired.md) — The timecode generator does not require active synchronization for a given source.
- [`AVCaptureTimecodeGenerator.SynchronizationStatus.sourceSelected`](synchronizationstatus/sourceselected.md) — A timecode source has been selected, but synchronization has not yet started.
- [`AVCaptureTimecodeGenerator.SynchronizationStatus.sourceUnavailable`](synchronizationstatus/sourceunavailable.md) — The timecode generator has failed to establish a connection with a given source.
- [`AVCaptureTimecodeGenerator.SynchronizationStatus.sourceUnsupported`](synchronizationstatus/sourceunsupported.md) — The timecode generator is receiving data from the source in an unrecognized format.
- [`AVCaptureTimecodeGenerator.SynchronizationStatus.synchronized`](synchronizationstatus/synchronized.md) — The timecode generator is successfully synchronized to the selected source, maintaining active timing alignment.
- [`AVCaptureTimecodeGenerator.SynchronizationStatus.synchronizing`](synchronizationstatus/synchronizing.md) — The timecode generator is actively synchronizing to the selected source.
- [`AVCaptureTimecodeGenerator.SynchronizationStatus.timedOut`](synchronizationstatus/timedout.md) — The synchronization has timed out.
- [`AVCaptureTimecodeGenerator.SynchronizationStatus.unknown`](synchronizationstatus/unknown.md) — The initial state before a source is selected or during error conditions.

### Initializers

- [`init(rawValue:)`](synchronizationstatus/init(rawvalue_)~856649.md)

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
- [`AVCaptureTimecode.Source`](../avcapturetimecode/source.md) — Describes a timecode source that a timecode generator can synchronize to.
- [`AVCaptureTimecode.SourceType`](../avcapturetimecode/sourcetype-swift.enum.md) — Defines possible sources for generating timecode in using a timecode generator.
- [`AVCaptureTimecode`](../avcapturetimecode.md) — This structure represents a timecode, adhering to SMPTE standards, which define precise time information and associated timestamps for video or audio synchronization.
- [`advanced(_:by:)`](../avcapturetimecode/advanced(__by_)~0c2132.md) — Generates a new timecode by adding a specified number of frames to the given timecode, handling overflow for seconds, minutes, and hours.
- [`createMetadataSampleBuffer(from:associatedWithPresentationTimeStamp:)`](../avcapturetimecode/createmetadatasamplebuffer(from_associatedwithpresentationtimestamp_)~28f5c7.md) — Creates a sample buffer containing Timecode Media Description metadata for integration with a video track.
- [`createMetadataSampleBuffer(from:forDuration:)`](../avcapturetimecode/createmetadatasamplebuffer(from_forduration_)~e18609.md) — Creates a sample buffer containing Timecode Media Description metadata for a specified duration.
