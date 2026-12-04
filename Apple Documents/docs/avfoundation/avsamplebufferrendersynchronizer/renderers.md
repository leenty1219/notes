---
title: "renderers"
path: /documentation/avfoundation/avsamplebufferrendersynchronizer/renderers
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrendersynchronizer/renderers
kind: property
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)"
---

# renderers

*Instance Property*

An array of queued sample buffer renderers currently attached to the synchronizer.

**Availability:** iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)

```swift
var renderers: [any AVQueuedSampleBufferRendering] { get }
```

## Discussion

This property includes all renderers that have been added to the synchronizer and haven’t been removed, including renderers that have been scheduled for removal, but have yet to be removed. This property is not KVO observable.

## See Also

### Managing renderers

- [`addRenderer(_:)`](addrenderer(__)~5787cd.md) — Adds a renderer to the list of renderers under the synchronizer’s control. *(deprecated)*
- [`removeRenderer(_:at:completionHandler:)`](removerenderer(__at_completionhandler_)~8e4883.md) — Removes a renderer from the synchronizer. *(deprecated)*
