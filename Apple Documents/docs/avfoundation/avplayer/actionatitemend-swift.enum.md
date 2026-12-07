---
title: "AVPlayer.ActionAtItemEnd"
path: /documentation/avfoundation/avplayer/actionatitemend-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avplayer/actionatitemend-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVPlayer.ActionAtItemEnd

*Enumeration*

The actions a player can take when it finishes playing.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum ActionAtItemEnd
```

## Topics

### Actions

- [`AVPlayer.ActionAtItemEnd.advance`](actionatitemend-swift.enum/advance.md) — The player should advance to the next item, if there is one.
- [`AVPlayer.ActionAtItemEnd.pause`](actionatitemend-swift.enum/pause.md) — The player should pause playing.
- [`AVPlayer.ActionAtItemEnd.none`](actionatitemend-swift.enum/none.md) — The player should do nothing.

### Initializers

- [`init(rawValue:)`](actionatitemend-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Responding when playback ends

- [`actionAtItemEnd`](actionatitemend-swift.property.md) — The action to perform when the current player item has finished playing.
