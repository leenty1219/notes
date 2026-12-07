---
title: "buffering"
path: /documentation/avkit/avinterfaceplaybackcontrollable/buffering
url: https://developer.apple.com/documentation/avkit/avinterfaceplaybackcontrollable/buffering
kind: property
module: AVKit
---

# buffering

*Instance Property*

Indicates whether the media source is currently buffering content. Returns YES when the source is loading data and cannot immediately continue playback. Must be key-value observable.

```occ
@property (nonatomic, readonly, getter=isBuffering) BOOL buffering;
```
