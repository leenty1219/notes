---
title: "subscript(_:)"
path: /documentation/avfoundation/avcapturesynchronizeddatacollection/subscript(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesynchronizeddatacollection/subscript(_:)
kind: subscript
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# subscript(_:)

*Instance Subscript*

Returns data captured by the specified capture output, using subscript syntax.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
subscript(key: AVCaptureOutput) -> AVCaptureSynchronizedData? { get }
```

## Parameters

- `key`: The capture output for which to retrieve data.

## Return Value

A synchronized data object corresponding to the specified capture output.

## Discussion

This call is equivalent to the [`synchronizedData(for:)`](synchronizeddata(for_)~f7f4e9.md) method, but allows subscript syntax.

## See Also

### Accessing synchronized data

- [`count`](count.md) — The number of synchronized data objects in the collection.
- [`synchronizedData(for:)`](synchronizeddata(for_)~f7f4e9.md) — Returns synchronized data captured by the specified capture output.
