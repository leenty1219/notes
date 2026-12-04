---
title: "audioTimePitchAlgorithm"
path: /documentation/avfoundation/avaudiomixinputparameters/audiotimepitchalgorithm
url: https://developer.apple.com/documentation/avfoundation/avaudiomixinputparameters/audiotimepitchalgorithm
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# audioTimePitchAlgorithm

*Instance Property*

The processing algorithm used to manage audio pitch for scaled audio edits.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var audioTimePitchAlgorithm: AVAudioTimePitchAlgorithm? { get }
```

## Discussion

The supported constants are defined in Time Pitch Algorithm Settings. An [`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md) will be raised if this property is set to a value other than the defined constants.

## See Also

### Getting the time pitch algorithm setting

- [`AVAudioTimePitchAlgorithm`](../avaudiotimepitchalgorithm.md) — An algorithm used to set the audio pitch as the rate changes.
