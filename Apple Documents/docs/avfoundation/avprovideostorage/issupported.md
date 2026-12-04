---
title: "isSupported"
path: /documentation/avfoundation/avprovideostorage/issupported
url: https://developer.apple.com/documentation/avfoundation/avprovideostorage/issupported
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# isSupported

*Type Property*

Whether Pro Video Storage is supported in its current configuration.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
class var isSupported: Bool { get }
```

## Return Value

`YES` if the device and OS support Pro Video Storage functionality; otherwise, `NO`.

## See Also

### Getting the shared storage

- [`shared`](shared.md) — Returns the singleton instance for Pro Video Storage.
