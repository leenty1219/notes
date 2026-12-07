---
title: "replenishCapacity(completionHandler:)"
path: /documentation/avfoundation/avprovideostorage/replenishcapacity(completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avprovideostorage/replenishcapacity(completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# replenishCapacity(completionHandler:)

*Instance Method*

Performs a best-effort attempt to restore Pro Video Storage to the initial capacity specified by the user in Settings app.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
func replenishCapacity(completionHandler: (@Sendable (Int, (any Error)?) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS*

```swift
func replenishCapacity() async throws -> Int
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS*

## Parameters

- `completionHandler`:  The completion handler is called on an arbitrary dispatch queue when the replenish operation finishes. The `remainingCapacity` parameter reflects the new size in bytes, which may be less than [`initialCapacity`](initialcapacity.md). If the operation fails, the `error` parameter is set and `remainingCapacity` is unchanged or -1 if there was a failure retrieving the value.

## Discussion

If there is enough readily available free space on the file system, Pro Video Storage will be resized to [`initialCapacity`](initialcapacity.md). Otherwise, this method will attempt to resize it near that value.

Pro Video Storage is busy when the replenish operation starts and is no longer busy when the completion handler is called.

## See Also

### Inspecting capacity

- [`initialCapacity`](initialcapacity.md) — Initial size of Pro Video Storage in bytes.
- [`remainingCapacity`](remainingcapacity.md) — Current size of Pro Video Storage in bytes.
