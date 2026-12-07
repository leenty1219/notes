---
title: "isEqual(_:)"
path: /documentation/avfaudio/avaudiochannellayout/isequal(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiochannellayout/isequal(_:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isEqual(_:)

*Instance Method*

Indicates whether another audio channel layout is exactly equal to the current layout.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isEqual(_ object: Any) -> Bool
```

## Parameters

- `object`: The audio channel layout object to compare.

## Return Value

A value of [`true`](../../swift/true.md) indicates whether they are equal; otherwise, [`false`](../../swift/false.md).

## See Also

### Getting audio channel layout properties

- [`AVAudioChannelCount`](../avaudiochannelcount.md) — The number of audio channels.
- [`channelCount`](channelcount.md) — The number of channels of audio data.
- [`layout`](layout.md) — The underlying audio channel layout.
- [`layoutTag`](layouttag.md) — The audio channel’s underlying layout tag.
