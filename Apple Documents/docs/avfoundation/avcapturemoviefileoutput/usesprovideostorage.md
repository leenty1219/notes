---
title: "usesProVideoStorage"
path: /documentation/avfoundation/avcapturemoviefileoutput/usesprovideostorage
url: https://developer.apple.com/documentation/avfoundation/avcapturemoviefileoutput/usesprovideostorage
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# usesProVideoStorage

*Instance Property*

Whether this movie file output is configured to write to Pro Video Storage.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
var usesProVideoStorage: Bool { get set }
```

## Discussion

Default is `NO`. Raises an exception if set to `YES` while proVideoStorageSupported is `NO`.
