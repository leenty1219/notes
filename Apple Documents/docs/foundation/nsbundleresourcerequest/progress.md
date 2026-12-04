---
title: "progress"
path: /documentation/foundation/nsbundleresourcerequest/progress
url: https://developer.apple.com/documentation/foundation/nsbundleresourcerequest/progress
kind: property
module: Foundation
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# progress

*Instance Property*

A reference to the progress object associated with the specified resource request. (read-only)

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
var progress: Progress { get }
```

## Discussion

This [`Progress`](../progress.md) object will begin updating after [`beginAccessingResources(completionHandler:)`](beginaccessingresources(completionhandler_)~d704a9.md) is called.

## See Also

### Related Documentation

- [`beginAccessingResources(completionHandler:)`](beginaccessingresources(completionhandler_)~d704a9.md) — Requests access to the resources marked with the managed tags. If any of the resources are not on the device, they are requested from the App Store. *(deprecated)*
