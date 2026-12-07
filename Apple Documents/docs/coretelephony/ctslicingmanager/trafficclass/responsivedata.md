---
title: "CTSlicingManager.TrafficClass.responsiveData"
path: /documentation/coretelephony/ctslicingmanager/trafficclass/responsivedata
url: https://developer.apple.com/documentation/coretelephony/ctslicingmanager/trafficclass/responsivedata
kind: case
module: Core Telephony
platforms: "iOS 26.3+, iPadOS 26.3+, Mac Catalyst 26.3+"
---

# CTSlicingManager.TrafficClass.responsiveData

*Case*

A traffic class for interactive data that requires quick response times.

**Availability:** iOS 26.3+, iPadOS 26.3+, Mac Catalyst 26.3+

```swift
case responsiveData
```

## Discussion

The responsive data traffic class optimizes for requests that people initiate and that benefit from low latency, such as web browsing, API calls, and interactive app features.

## See Also

### Traffic classes

- [`CTSlicingManager.TrafficClass.any`](any.md) — A traffic class for general-purpose network traffic without specific QoS requirements.
- [`CTSlicingManager.TrafficClass.background`](background.md) — A traffic class for non-urgent background data transfers.
- [`CTSlicingManager.TrafficClass.avStreaming`](avstreaming.md) — A traffic class for audio and video streaming.
- [`CTSlicingManager.TrafficClass.responsiveAV`](responsiveav.md) — A traffic class for real-time audio and video communication.
- [`CTSlicingManager.TrafficClass.video`](video.md) — A traffic class for video data transmission.
- [`CTSlicingManager.TrafficClass.voice`](voice.md) — A traffic class for voice communication with highest priority and lowest latency.
- [`CTSlicingManager.TrafficClass.signaling`](signaling.md) — A traffic class for network signaling and control messages.
