---
title: "hasAudio"
path: /documentation/avkit/avplaybackuserinterfacevolumecontrollable-5ystg/hasaudio
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacevolumecontrollable-5ystg/hasaudio
kind: property
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# hasAudio

*Instance Property*

Indicates whether the media contains audio tracks and can produce sound output. Returns NO for video-only content, silent content, or when audio tracks are unavailable. Must be key-value observable.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```occ
@property (nonatomic, readonly) BOOL hasAudio;
```
