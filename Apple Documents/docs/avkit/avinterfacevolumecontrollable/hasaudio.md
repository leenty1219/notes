---
title: "hasAudio"
path: /documentation/avkit/avinterfacevolumecontrollable/hasaudio
url: https://developer.apple.com/documentation/avkit/avinterfacevolumecontrollable/hasaudio
kind: property
module: AVKit
---

# hasAudio

*Instance Property*

Indicates whether the media contains audio tracks and can produce sound output. Returns NO for video-only content, silent content, or when audio tracks are unavailable. Must be key-value observable.

```occ
@property (nonatomic, readonly) BOOL hasAudio;
```
