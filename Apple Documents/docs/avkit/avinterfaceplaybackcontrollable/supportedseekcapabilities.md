---
title: "supportedSeekCapabilities"
path: /documentation/avkit/avinterfaceplaybackcontrollable/supportedseekcapabilities
url: https://developer.apple.com/documentation/avkit/avinterfaceplaybackcontrollable/supportedseekcapabilities
kind: property
module: AVKit
---

# supportedSeekCapabilities

*Instance Property*

An option set indicating which timeline navigation operations are supported by this media source. This property defines the available navigation capabilities, including precise seeking to specific time positions and accelerated scanning for fast-forward/rewind operations. The supported modes may vary based on content type, licensing restrictions, or technical limitations of the underlying media format. Must be key-value observable.

```occ
@property (nonatomic, readonly) AVInterfaceSeekCapabilities supportedSeekCapabilities;
```
