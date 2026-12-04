---
title: "isDeferredStartSupported"
path: /documentation/avfoundation/avcaptureoutput/isdeferredstartsupported
url: https://developer.apple.com/documentation/avfoundation/avcaptureoutput/isdeferredstartsupported
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# isDeferredStartSupported

*Instance Property*

A `BOOL` value that indicates whether the output supports deferred start.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var isDeferredStartSupported: Bool { get }
```

## Discussion

You can only set the [`isDeferredStartEnabled`](isdeferredstartenabled.md) property value to `true` if the output supports deferred start.

## See Also

### Managing deferred start

- [`isDeferredStartEnabled`](isdeferredstartenabled.md) — A Boolean value that indicates whether to defer starting this capture output.
