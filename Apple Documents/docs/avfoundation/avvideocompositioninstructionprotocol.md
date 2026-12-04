---
title: "AVVideoCompositionInstructionProtocol"
path: /documentation/avfoundation/avvideocompositioninstructionprotocol
url: https://developer.apple.com/documentation/avfoundation/avvideocompositioninstructionprotocol
kind: protocol
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# AVVideoCompositionInstructionProtocol

*Protocol*

A protocol that defines the interface for a video composition instruction.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
protocol AVVideoCompositionInstructionProtocol : NSObjectProtocol, Sendable
```

## Overview

A video composition maintains an array of instructions that describe how to compose its content.

## Topics

### Getting track ID settings

- [`passthroughTrackID`](avvideocompositioninstructionprotocol/passthroughtrackid.md) — An identifier of a source track to pass through without compositing.
- [`requiredSourceTrackIDs`](avvideocompositioninstructionprotocol/requiredsourcetrackids.md) — The identifiers of the video tracks the instruction requires to compose frames.
- [`requiredSourceSampleDataTrackIDs`](avvideocompositioninstructionprotocol/requiredsourcesampledatatrackids.md) — The identifiers of the sample data tracks the instruction requires to compose frames.

### Getting tweening settings

- [`containsTweening`](avvideocompositioninstructionprotocol/containstweening.md) — A Boolean value that indicates whether the composition contains tweening.

### Getting post-processing status

- [`enablePostProcessing`](avvideocompositioninstructionprotocol/enablepostprocessing.md) — A Boolean value that indicates whether the composition enables post-processing.

### Getting timing settings

- [`timeRange`](avvideocompositioninstructionprotocol/timerange.md) — The time range during which the instruction is effective.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`AVMutableVideoCompositionInstruction`](avmutablevideocompositioninstruction.md) — A mutable video composition instruction subclass. *(deprecated)*
- [`AVVideoCompositionInstruction`](avvideocompositioninstruction-swift.class.md) — An operation that a compositor performs.

## See Also

### Specifying composition instructions

- [`instructions`](avmutablevideocomposition/instructions.md) — The video composition instructions. *(deprecated)*
