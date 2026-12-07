---
title: "startReading()"
path: /documentation/avfoundation/avassetreader/startreading()
url: https://developer.apple.com/documentation/avfoundation/avassetreader/startreading()
kind: method
module: AVFoundation
platforms: "iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# startReading()

*Instance Method*

Prepares the asset reader to start reading sample buffers from the asset.

**Availability:** iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func startReading() -> Bool
```

## Return Value

`true` if the reader is able to start reading; otherwise, `false`.

## Discussion

If this method returns `false`, you can determine the reason by checking the values of the [`status`](status-swift.property.md) and [`error`](error.md) properties.

## See Also

### Controlling reading

- [`start()`](start().md) — Prepares the reader to read media data from the asset.
- [`cancelReading()`](cancelreading().md) — Cancels any background work and stops the reader’s outputs from reading more samples.
