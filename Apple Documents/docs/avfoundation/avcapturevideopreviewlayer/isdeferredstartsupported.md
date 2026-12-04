---
title: "isDeferredStartSupported"
path: /documentation/avfoundation/avcapturevideopreviewlayer/isdeferredstartsupported
url: https://developer.apple.com/documentation/avfoundation/avcapturevideopreviewlayer/isdeferredstartsupported
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# isDeferredStartSupported

*Instance Property*

A `BOOL` value that indicates whether the preview layer supports deferred start.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var isDeferredStartSupported: Bool { get }
```

## Discussion

You can only set the [`isDeferredStartEnabled`](isdeferredstartenabled.md) property to `true` if the preview layer supports deferred start.

## See Also

### Configuring deferred start

- [`isDeferredStartEnabled`](isdeferredstartenabled.md) — A `BOOL` value that indicates whether to defer starting this preview layer.
