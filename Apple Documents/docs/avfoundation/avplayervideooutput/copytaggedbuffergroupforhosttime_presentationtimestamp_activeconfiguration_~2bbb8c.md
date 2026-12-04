---
title: "copyTaggedBufferGroupForHostTime:presentationTimeStamp:activeConfiguration:"
path: /documentation/avfoundation/avplayervideooutput/copytaggedbuffergroupforhosttime:presentationtimestamp:activeconfiguration:
url: https://developer.apple.com/documentation/avfoundation/avplayervideooutput/copytaggedbuffergroupforhosttime:presentationtimestamp:activeconfiguration:
kind: method
module: AVFoundation
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS 1.1+, watchOS 10.2+"
---

# copyTaggedBufferGroupForHostTime:presentationTimeStamp:activeConfiguration:

*Instance Method*

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS 1.1+, watchOS 10.2+

```occ
- (CMTaggedBufferGroupRef) copyTaggedBufferGroupForHostTime:(CMTime) hostTime presentationTimeStamp:(CMTime *) presentationTimeStampOut activeConfiguration:(AVPlayerVideoOutputConfiguration **) activeConfigurationOut;
```

## See Also

### Accessing video data

- [`AVPlayerVideoOutput.Configuration`](configuration.md) — An object that provides configuration information for the related player item.
