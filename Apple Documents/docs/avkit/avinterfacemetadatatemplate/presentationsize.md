---
title: "presentationSize"
path: /documentation/avkit/avinterfacemetadatatemplate/presentationsize
url: https://developer.apple.com/documentation/avkit/avinterfacemetadatatemplate/presentationsize
kind: property
module: AVKit
---

# presentationSize

*Instance Property*

The natural pixel dimensions of the video content for display purposes. This represents the encoded size of the video stream and can be used to determine aspect ratio and optimal presentation layout. For audio-only content, this value is CGSizeZero.

```occ
@property (nonatomic, readwrite) CGSize presentationSize;
```
