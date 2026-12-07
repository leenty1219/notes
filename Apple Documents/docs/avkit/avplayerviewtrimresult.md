---
title: "AVPlayerViewTrimResult"
path: /documentation/avkit/avplayerviewtrimresult
url: https://developer.apple.com/documentation/avkit/avplayerviewtrimresult
kind: enum
module: AVKit
platforms: "macOS 10.9+"
---

# AVPlayerViewTrimResult

*Enumeration*

Constants that specify an action a user takes when trimming media in a player view.

**Availability:** macOS 10.9+

```swift
enum AVPlayerViewTrimResult
```

## Topics

### Creating a trim result

- [`init(rawValue:)`](avplayerviewtrimresult/init(rawvalue_)~856649.md)

### Trim results

- [`AVPlayerViewTrimResult.okButton`](avplayerviewtrimresult/okbutton.md) — The user clicked the Trim button.
- [`AVPlayerViewTrimResult.cancelButton`](avplayerviewtrimresult/cancelbutton.md) — The user clicked the Cancel button.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Media trimming and export

- [Implementing trimming in a macOS player](implementing-trimming-in-a-macos-player.md) — Provide a QuickTime media-trimming experience in your macOS app.
- [Trimming and exporting media in visionOS](trimming-and-exporting-media-in-visionos.md) — Display standard controls in your app to edit the timeline of the currently playing media.
