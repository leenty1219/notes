---
title: "sidecarURL"
path: /documentation/avfoundation/avpartialasyncproperty/sidecarurl
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/sidecarurl
kind: property
module: AVFoundation
platforms: "macOS 26.0+"
---

# sidecarURL

*Type Property*

The sidecar URL used by the MediaExtension. The sidecar URL is returned only if the MediaExtension format reader supports sidecar files, and implements this property [MEFileInfo setSidecarFilename:]. Will return nil otherwise.

**Availability:** macOS 26.0+

```swift
static var sidecarURL: AVAsyncProperty<Root, URL?> { get }
```

## See Also

### Describing a property

- [`description`](description.md) — A description of the object.
