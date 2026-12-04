---
title: "dynamicRangeControlConfiguration"
path: /documentation/avfaudio/avaudioconverter/dynamicrangecontrolconfiguration
url: https://developer.apple.com/documentation/avfaudio/avaudioconverter/dynamicrangecontrolconfiguration
kind: property
module: AVFAudio
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# dynamicRangeControlConfiguration

*Instance Property*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var dynamicRangeControlConfiguration: AVAudioDynamicRangeControlConfiguration { get set }
```

## Discussion

Encoder Dynamic Range Control (DRC) configuration.

When supported by the encoder, this property controls which configuration is applied when a bitstream is generated.  Note: This is only supported when compressing audio to formats which support it.

## See Also

### Managing packet dependencies

- [`audioSyncPacketFrequency`](audiosyncpacketfrequency.md)
- [`contentSource`](contentsource.md)
- [`AVAudioContentSource`](../avaudiocontentsource.md)
- [`AVAudioDynamicRangeControlConfiguration`](../avaudiodynamicrangecontrolconfiguration.md)
