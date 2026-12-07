---
title: "initialCapacity"
path: /documentation/avfoundation/avprovideostorage/initialcapacity
url: https://developer.apple.com/documentation/avfoundation/avprovideostorage/initialcapacity
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# initialCapacity

*Instance Property*

Initial size of Pro Video Storage in bytes.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
var initialCapacity: Int { get }
```

## Return Value

0 if Pro Video Storage is not configured or -1 if there was a failure while extracting information from it.

## Discussion

The initial capacity is defined by the user via the Settings app.

## See Also

### Inspecting capacity

- [`remainingCapacity`](remainingcapacity.md) — Current size of Pro Video Storage in bytes.
- [`replenishCapacity(completionHandler:)`](replenishcapacity(completionhandler_)~cde2b0.md) — Performs a best-effort attempt to restore Pro Video Storage to the initial capacity specified by the user in Settings app.
