---
title: "init(asset:title:)"
path: /documentation/avfoundation/avassetdownloadconfiguration/init(asset:title:)
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadconfiguration/init(asset:title:)
kind: init
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(asset:title:)

*Initializer*

Creates a download configuration for a media asset.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 10.0+

```swift
convenience init(asset: AVURLAsset, title: String)
```

## Parameters

- `asset`: The asset the task downloads.
- `title`: A human-readable title for this asset. The system displays this value in the usage pane of the Settings app; choose a title suitable for display in the user’s preferred language.
