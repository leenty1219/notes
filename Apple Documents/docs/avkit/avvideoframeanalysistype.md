---
title: "AVVideoFrameAnalysisType"
path: /documentation/avkit/avvideoframeanalysistype
url: https://developer.apple.com/documentation/avkit/avvideoframeanalysistype
kind: struct
module: AVKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# AVVideoFrameAnalysisType

*Structure*

Constants that define the types of analysis a player view controller may perform on a paused video frame.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
struct AVVideoFrameAnalysisType
```

## Topics

### Analysis types

- [`default`](avvideoframeanalysistype/default.md) — The default types of analysis to perform.
- [`text`](avvideoframeanalysistype/text.md) — A type that finds text in a paused video frame.
- [`subject`](avvideoframeanalysistype/subject.md) — A type that finds a subject that a user can copy out of frame.
- [`visualSearch`](avvideoframeanalysistype/visualsearch.md) — A type that identifies objects, landmarks, art, and so on.
- [`machineReadableCode`](avvideoframeanalysistype/machinereadablecode.md) — A type that recognizes machine-readable codes, such as QR codes.

### Initializers

- [`init(rawValue:)`](avvideoframeanalysistype/init(rawvalue_)~856649.md) — Creates a type from a string value.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Configuring frame analysis

- [`allowsVideoFrameAnalysis`](avplayerview/allowsvideoframeanalysis.md) — A Boolean value that indicates whether to perform video frame analysis.
- [`videoFrameAnalysisTypes`](avplayerview/videoframeanalysistypes.md)
