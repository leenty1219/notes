---
title: "ready"
path: /documentation/avkit/avinterfaceplaybackcontrollable/ready
url: https://developer.apple.com/documentation/avkit/avinterfaceplaybackcontrollable/ready
kind: property
module: AVKit
---

# ready

*Instance Property*

Indicates whether the media source is ready for playback operations. Returns YES when the source has sufficient data and is prepared to begin playback. Use this property to determine when playback controls should be enabled and when the media can respond to play requests. Must be key-value observable.

```occ
@property (nonatomic, readonly, getter=isReady) BOOL ready;
```
