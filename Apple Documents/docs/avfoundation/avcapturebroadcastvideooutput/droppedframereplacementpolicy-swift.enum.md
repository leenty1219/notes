---
title: "AVCaptureBroadcastVideoOutput.DroppedFrameReplacementPolicy"
path: /documentation/avfoundation/avcapturebroadcastvideooutput/droppedframereplacementpolicy-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcapturebroadcastvideooutput/droppedframereplacementpolicy-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# AVCaptureBroadcastVideoOutput.DroppedFrameReplacementPolicy

*Enumeration*

Constants indicating the replacement policy when a video frame is dropped.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
enum DroppedFrameReplacementPolicy
```

## Overview

These constants specify how the broadcast video output should handle dropped frames by providing replacement content.

## Topics

### Enumeration Cases

- [`AVCaptureBroadcastVideoOutput.DroppedFrameReplacementPolicy.blackFrame`](droppedframereplacementpolicy-swift.enum/blackframe.md) — Insert a black frame as replacement. When a frame is dropped, a black frame is inserted at the expected presentation time. This maintains output timing continuity while providing a clear visual indication of the dropped frame.
- [`AVCaptureBroadcastVideoOutput.DroppedFrameReplacementPolicy.repeatPreviousFrame`](droppedframereplacementpolicy-swift.enum/repeatpreviousframe.md) — Repeat the previous frame as replacement. When a frame is dropped, the most recent successfully output frame is repeated at the expected presentation time. This is the default behavior and provides smoother visual continuity.

### Initializers

- [`init(rawValue:)`](droppedframereplacementpolicy-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
