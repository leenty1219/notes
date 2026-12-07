---
title: "remainingCapacity"
path: /documentation/avfoundation/avprovideostorage/remainingcapacity
url: https://developer.apple.com/documentation/avfoundation/avprovideostorage/remainingcapacity
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# remainingCapacity

*Instance Property*

Current size of Pro Video Storage in bytes.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
var remainingCapacity: Int { get }
```

## Return Value

0 if Pro Video Storage is not configured or -1 if there was a failure while extracting information from it.

## Discussion

The remaining capacity decreases as recordings are captured.

## See Also

### Inspecting capacity

- [`initialCapacity`](initialcapacity.md) — Initial size of Pro Video Storage in bytes.
- [`replenishCapacity(completionHandler:)`](replenishcapacity(completionhandler_)~cde2b0.md) — Performs a best-effort attempt to restore Pro Video Storage to the initial capacity specified by the user in Settings app.
