---
title: "audioOnly"
path: /documentation/avkit/avinterfacemetadata/audioonly
url: https://developer.apple.com/documentation/avkit/avinterfacemetadata/audioonly
kind: property
module: AVKit
---

# audioOnly

*Instance Property*

Indicates whether the content is audio-only (no video component). Used to optimize UI layout and player controls for audio-focused presentations. When YES, video-related controls and layouts should be hidden or adapted for audio-only playback experiences.

```occ
@property (nonatomic, readonly, getter=isAudioOnly) BOOL audioOnly;
```
