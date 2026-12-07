---
title: "synchronizedData(for:)"
path: /documentation/avfoundation/avcapturesynchronizeddatacollection/synchronizeddata(for:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesynchronizeddatacollection/synchronizeddata(for:)
kind: method
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# synchronizedData(for:)

*Instance Method*

Returns synchronized data captured by the specified capture output.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
func synchronizedData(for captureOutput: AVCaptureOutput) -> AVCaptureSynchronizedData?
```

## Parameters

- `captureOutput`: The capture output for which to retrieve data.

## Return Value

A synchronized data object corresponding to the specified capture output.

## See Also

### Accessing synchronized data

- [`count`](count.md) — The number of synchronized data objects in the collection.
- [`subscript(_:)`](subscript(__)~a99b68.md) — Returns data captured by the specified capture output, using subscript syntax.
