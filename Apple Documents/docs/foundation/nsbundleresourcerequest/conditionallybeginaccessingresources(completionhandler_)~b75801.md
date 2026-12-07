---
title: "conditionallyBeginAccessingResources(completionHandler:)"
path: /documentation/foundation/nsbundleresourcerequest/conditionallybeginaccessingresources(completionhandler:)
url: https://developer.apple.com/documentation/foundation/nsbundleresourcerequest/conditionallybeginaccessingresources(completionhandler:)
kind: method
module: Foundation
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# conditionallyBeginAccessingResources(completionHandler:)

*Instance Method*

Checks whether the resources marked with the tags managed by the request are already on the device. If all of the resources are on the device, you can begin accessing those resources.

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
func conditionallyBeginAccessingResources(completionHandler: @escaping @Sendable (Bool) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

```swift
func conditionallyBeginAccessingResources() async -> Bool
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

## Parameters

- `completionHandler`: A block called when the availability of the resources has been checked.

  The block takes the following parameter:

  - **resourcesAvailable**: Returns [`true`](../../swift/true.md) if all of the resources marked with the tags managed by the request are already on the device. Returns [`false`](../../swift/false.md) if any of the resources are not on the device.

## Discussion

If the resources marked with the tags managed by the request are already on the device, you can start accessing them as soon as the completion handler is called with `resourcesAvailable` set to [`true`](../../swift/true.md). If all of the resources are not already available, you need to call [`beginAccessingResources(completionHandler:)`](beginaccessingresources(completionhandler_)~d704a9.md) to download them from the App Store.

> **Important**
>
>  If `resourcesAvailable` is [`true`](../../swift/true.md), do not call [`beginAccessingResources(completionHandler:)`](beginaccessingresources(completionhandler_)~d704a9.md). You must call this method or [`beginAccessingResources(completionHandler:)`](beginaccessingresources(completionhandler_)~d704a9.md) before accessing any resources marked with the tags managed by the request.

## See Also

### Requesting resources

- [`beginAccessingResources(completionHandler:)`](beginaccessingresources(completionhandler_)~d704a9.md) — Requests access to the resources marked with the managed tags. If any of the resources are not on the device, they are requested from the App Store. *(deprecated)*
- [`endAccessingResources()`](endaccessingresources().md) — Informs the system that you have finished accessing the resources marked with the tags managed by the request. *(deprecated)*
