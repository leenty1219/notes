---
title: "contentSource"
path: /documentation/avfaudio/avaudioconverter/contentsource
url: https://developer.apple.com/documentation/avfaudio/avaudioconverter/contentsource
kind: property
module: AVFAudio
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# contentSource

*Instance Property*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var contentSource: AVAudioContentSource { get set }
```

## Discussion

Index to select a pre-defined content source type that describes the content type and how it was generated.  Note: This is only supported when compressing audio to formats which support it.

## See Also

### Managing packet dependencies

- [`audioSyncPacketFrequency`](audiosyncpacketfrequency.md)
- [`AVAudioContentSource`](../avaudiocontentsource.md)
- [`dynamicRangeControlConfiguration`](dynamicrangecontrolconfiguration.md)
- [`AVAudioDynamicRangeControlConfiguration`](../avaudiodynamicrangecontrolconfiguration.md)
