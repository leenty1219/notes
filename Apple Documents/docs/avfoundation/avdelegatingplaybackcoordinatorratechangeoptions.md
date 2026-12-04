---
title: "AVDelegatingPlaybackCoordinatorRateChangeOptions"
path: /documentation/avfoundation/avdelegatingplaybackcoordinatorratechangeoptions
url: https://developer.apple.com/documentation/avfoundation/avdelegatingplaybackcoordinatorratechangeoptions
kind: struct
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# AVDelegatingPlaybackCoordinatorRateChangeOptions

*Structure*

Constants that define rate change options.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
struct AVDelegatingPlaybackCoordinatorRateChangeOptions
```

## Topics

### Rate change options

- [`playImmediately`](avdelegatingplaybackcoordinatorratechangeoptions/playimmediately.md) — Indicates that the coordinator should begin playback as soon as possible, regardless of other participant’s readiness or suspensions.

### Initializers

- [`init(rawValue:)`](avdelegatingplaybackcoordinatorratechangeoptions/init(rawvalue_)~856649.md) — Creates a rate change option with a string.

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

### Coordinating state changes

- [`coordinateRateChange(to:options:)`](avdelegatingplaybackcoordinator/coordinateratechange(to_options_)~e8cfa2.md) — Coordinates a rate change across all participants, waiting for others to become ready, if necessary.
- [`coordinateSeek(to:options:)`](avdelegatingplaybackcoordinator/coordinateseek(to_options_)~815a07.md) — Coordinates a seek to the specified time for all connected participants.
- [`transitionToItem(withIdentifier:proposingInitialTimingBasedOn:)`](avdelegatingplaybackcoordinator/transitiontoitem(withidentifier_proposinginitialtimingbasedon_)~e945ca.md) — Tells the coordinator to transition to a new item.
- [`reapplyCurrentItemStateToPlaybackControlDelegate()`](avdelegatingplaybackcoordinator/reapplycurrentitemstatetoplaybackcontroldelegate().md) — Tells the coordinator to reissue current play state commands to synchronize the current item to the state of other participants.
- [`AVDelegatingPlaybackCoordinatorSeekOptions`](avdelegatingplaybackcoordinatorseekoptions.md) — Constants that define seek options.
