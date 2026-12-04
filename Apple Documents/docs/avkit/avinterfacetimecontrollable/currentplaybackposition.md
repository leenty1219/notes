---
title: "currentPlaybackPosition"
path: /documentation/avkit/avinterfacetimecontrollable/currentplaybackposition
url: https://developer.apple.com/documentation/avkit/avinterfacetimecontrollable/currentplaybackposition
kind: property
module: AVKit
---

# currentPlaybackPosition

*Instance Property*

The current playback position within the media time, expressed in seconds from the start of the content. This value should be within the bounds defined by the start and duration properties and represents the exact temporal position of playback. Must be key-value observable.

```occ
@property (nonatomic, readwrite) CMTime currentPlaybackPosition;
```
