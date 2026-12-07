---
title: "AVPlayerInterstitialEvent.SkippableEventState"
path: /documentation/avfoundation/avplayerinterstitialevent/skippableeventstate
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialevent/skippableeventstate
kind: enum
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AVPlayerInterstitialEvent.SkippableEventState

*Enumeration*

These constants describe the state for a skippable AVPlayerInterstitialEvent.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum SkippableEventState
```

## Topics

### Event states

- [`AVPlayerInterstitialEvent.SkippableEventState.eligible`](skippableeventstate/eligible.md) — Indicates that the interstitial event is currently skippable.
- [`AVPlayerInterstitialEvent.SkippableEventState.noLongerEligible`](skippableeventstate/nolongereligible.md) — Indicates that the interstitial event is no longer eligible to be skipped.
- [`AVPlayerInterstitialEvent.SkippableEventState.notSkippable`](skippableeventstate/notskippable.md) — Indicates that the interstitial event is not skippable.
- [`AVPlayerInterstitialEvent.SkippableEventState.notYetEligible`](skippableeventstate/notyeteligible.md) — Indicates that the interstitial event will eventually become eligible to be skipped.

### Initializers

- [`init(rawValue:)`](skippableeventstate/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing skipping behavior

- [`skipControlLocalizedLabelBundleKey`](skipcontrollocalizedlabelbundlekey.md) — The key defined in the AVPlayerInterstitialEventController’s localizedStringsBundle that points to the localized label for the skip button.
- [`skipControlTimeRange`](skipcontroltimerange.md) — The time range within the duration of the interstitial event for which a skip button should be displayed.
