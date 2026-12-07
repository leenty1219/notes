---
title: "append(_:)"
path: /documentation/avfoundation/avcapturemetadatainput/append(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturemetadatainput/append(_:)
kind: method
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# append(_:)

*Instance Method*

Provides metadata to the capture session.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
func append(_ metadata: AVTimedMetadataGroup) throws
```

## Parameters

- `metadata`: A timed group of metadata. To denote a period of no metadata, pass an empty [`AVTimedMetadataGroup`](../avtimedmetadatagroup.md).
