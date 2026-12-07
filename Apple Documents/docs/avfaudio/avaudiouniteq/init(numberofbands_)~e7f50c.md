---
title: "init(numberOfBands:)"
path: /documentation/avfaudio/avaudiouniteq/init(numberofbands:)
url: https://developer.apple.com/documentation/avfaudio/avaudiouniteq/init(numberofbands:)
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# init(numberOfBands:)

*Initializer*

Creates an audio unit equalizer object with the specified number of bands.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
init(numberOfBands: Int)
```

## Parameters

- `numberOfBands`: The number of bands that the equalizer creates.

## Return Value

A new `AVAudioUnitEQ` instance.

## See Also

### Related Documentation

- [`bands`](bands.md) — An array of equalizer filter parameters.
