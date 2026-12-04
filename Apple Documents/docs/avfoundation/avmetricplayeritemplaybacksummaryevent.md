---
title: "AVMetricPlayerItemPlaybackSummaryEvent"
path: /documentation/avfoundation/avmetricplayeritemplaybacksummaryevent
url: https://developer.apple.com/documentation/avfoundation/avmetricplayeritemplaybacksummaryevent
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AVMetricPlayerItemPlaybackSummaryEvent

*Class*

An event that represents the combined metrics for the entire playback session.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
class AVMetricPlayerItemPlaybackSummaryEvent
```

## Topics

### Inspecting the event

- [`errorEvent`](avmetricplayeritemplaybacksummaryevent/errorevent.md)
- [`mediaResourceRequestCount`](avmetricplayeritemplaybacksummaryevent/mediaresourcerequestcount.md)
- [`playbackDuration`](avmetricplayeritemplaybacksummaryevent/playbackduration.md)
- [`recoverableErrorCount`](avmetricplayeritemplaybacksummaryevent/recoverableerrorcount.md)
- [`stallCount`](avmetricplayeritemplaybacksummaryevent/stallcount.md)
- [`timeSpentInInitialStartup`](avmetricplayeritemplaybacksummaryevent/timespentininitialstartup.md)
- [`timeSpentRecoveringFromStall`](avmetricplayeritemplaybacksummaryevent/timespentrecoveringfromstall.md)
- [`timeWeightedAverageBitrate`](avmetricplayeritemplaybacksummaryevent/timeweightedaveragebitrate.md)
- [`timeWeightedPeakBitrate`](avmetricplayeritemplaybacksummaryevent/timeweightedpeakbitrate.md)
- [`variantSwitchCount`](avmetricplayeritemplaybacksummaryevent/variantswitchcount.md)

## Relationships

### Inherits From

- [`AVMetricEvent`](avmetricevent.md) — A base class that represents a metric event.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Transport control

- [`AVMetricPlayerItemRateChangeEvent`](avmetricplayeritemratechangeevent.md) — An event that represents when the playback rate changes.
- [`AVMetricPlayerItemSeekDidCompleteEvent`](avmetricplayeritemseekdidcompleteevent.md) — An event that represents when the playback seek completes.
- [`AVMetricPlayerItemSeekEvent`](avmetricplayeritemseekevent.md) — An event that represents when a playback seek occurs.
