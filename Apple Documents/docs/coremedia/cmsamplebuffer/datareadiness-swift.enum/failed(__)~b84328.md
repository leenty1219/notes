---
title: "CMSampleBuffer.DataReadiness.failed(_:)"
path: /documentation/coremedia/cmsamplebuffer/datareadiness-swift.enum/failed(_:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/datareadiness-swift.enum/failed(_:)
kind: case
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBuffer.DataReadiness.failed(_:)

*Case*

The system failed to load the media data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
case failed(OSStatus)
```

## Parameters

- `status`: An `OSStatus` value that indicates the cause of the failure.

## See Also

### States

- [`CMSampleBuffer.DataReadiness.notReady`](notready.md) — The media data isn’t ready to use.
- [`CMSampleBuffer.DataReadiness.ready`](ready.md) — The media data is ready to use.
