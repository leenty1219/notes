---
title: "constituentFileURLs"
path: /documentation/avfoundation/avpartialasyncproperty/constituentfileurls
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/constituentfileurls
kind: property
module: AVFoundation
platforms: "macOS 27.0+"
---

# constituentFileURLs

*Type Property*

The list of file URLs used by the MediaExtension that constitute the asset. The list of file URLs that constitute the asset are returned only for QuickTime reference movies, or if the MediaExtension format reader implements this property [MEFileInfo setConstituentFileNames:].

**Availability:** macOS 27.0+

```swift
static var constituentFileURLs: AVAsyncProperty<Root, [URL]> { get }
```
