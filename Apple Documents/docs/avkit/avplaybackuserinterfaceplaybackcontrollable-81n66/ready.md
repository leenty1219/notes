---
title: "ready"
path: /documentation/avkit/avplaybackuserinterfaceplaybackcontrollable-81n66/ready
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfaceplaybackcontrollable-81n66/ready
kind: property
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# ready

*Instance Property*

Indicates whether the media source is ready to begin playback. This property should transition from NO to YES once the source has loaded enough data to start playback, and should not revert. Use `isBuffering` to track temporary stalls that may occur after this point. Must be key-value observable.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```occ
@property (nonatomic, readonly, getter=isReady) BOOL ready;
```
