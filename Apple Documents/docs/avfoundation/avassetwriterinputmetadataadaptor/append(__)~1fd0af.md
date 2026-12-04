---
title: "append(_:)"
path: /documentation/avfoundation/avassetwriterinputmetadataadaptor/append(_:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinputmetadataadaptor/append(_:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# append(_:)

*Instance Method*

Appends a timed metadata group to the adaptor.

**Availability:** iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func append(_ timedMetadataGroup: AVTimedMetadataGroup) -> Bool
```

## Parameters

- `timedMetadataGroup`: The timed metadata group to append.

## Return Value

[`true`](../../swift/true.md) if the adaptor appends the group; otherwise, [`false`](../../swift/false.md).

## Discussion

The timing of metadata items in the output asset correspond to the time range of the timed metadata group, regardless of the values of their individual time and duration properties.

> **Important**
>
>  Only call this method after you’ve attached the related input to the asset writer and called its [`startWriting()`](../avassetwriter/startwriting().md) method.
