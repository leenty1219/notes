---
title: "endAccessingResources()"
path: /documentation/foundation/nsbundleresourcerequest/endaccessingresources()
url: https://developer.apple.com/documentation/foundation/nsbundleresourcerequest/endaccessingresources()
kind: method
module: Foundation
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# endAccessingResources()

*Instance Method*

Informs the system that you have finished accessing the resources marked with the tags managed by the request.

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
func endAccessingResources()
```

## Discussion

Call this method as soon as you have finished using the tags managed by this request. If needed, this method will be called by the system when the resource request object is deallocated.

> **Important**
>
>  The callback from [`beginAccessingResources(completionHandler:)`](beginaccessingresources(completionhandler_)~d704a9.md) or [`conditionallyBeginAccessingResources(completionHandler:)`](conditionallybeginaccessingresources(completionhandler_)~b75801.md) must have completed before calling [`endAccessingResources()`](endaccessingresources().md).

## See Also

### Requesting resources

- [`beginAccessingResources(completionHandler:)`](beginaccessingresources(completionhandler_)~d704a9.md) — Requests access to the resources marked with the managed tags. If any of the resources are not on the device, they are requested from the App Store. *(deprecated)*
- [`conditionallyBeginAccessingResources(completionHandler:)`](conditionallybeginaccessingresources(completionhandler_)~b75801.md) — Checks whether the resources marked with the tags managed by the request are already on the device. If all of the resources are on the device, you can begin accessing those resources. *(deprecated)*
