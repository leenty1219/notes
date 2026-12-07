---
title: "start()"
path: /documentation/avfoundation/avassetreader/start()
url: https://developer.apple.com/documentation/avfoundation/avassetreader/start()
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# start()

*Instance Method*

Prepares the reader to read media data from the asset.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func start() throws
```

## Discussion

> **Throws**
>
> An error if reading fails to start.

## See Also

### Controlling reading

- [`startReading()`](startreading().md) — Prepares the asset reader to start reading sample buffers from the asset. *(deprecated)*
- [`cancelReading()`](cancelreading().md) — Cancels any background work and stops the reader’s outputs from reading more samples.
