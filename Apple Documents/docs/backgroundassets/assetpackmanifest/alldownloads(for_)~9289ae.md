---
title: "allDownloads(for:)"
path: /documentation/backgroundassets/assetpackmanifest/alldownloads(for:)
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanifest/alldownloads(for:)
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# allDownloads(for:)

*Instance Method*

Creates download objects for every applicable asset pack in this manifest, which can be scheduled with the download manager.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func allDownloads(for contentRequest: BAContentRequest?) -> Set<BADownload>
```

## Parameters

- `contentRequest`: The content request for the current extension invocation. Pass `nil` if when calling this method in your main app.

## Return Value

A collection of download objects.
