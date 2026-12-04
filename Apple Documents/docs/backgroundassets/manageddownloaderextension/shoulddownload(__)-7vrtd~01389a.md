---
title: "shouldDownload(_:)"
path: /documentation/backgroundassets/manageddownloaderextension/shoulddownload(_:)-7vrtd
url: https://developer.apple.com/documentation/backgroundassets/manageddownloaderextension/shoulddownload(_:)-7vrtd
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# shouldDownload(_:)

*Instance Method*

Determines whether a particular asset pack should be downloaded.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func shouldDownload(_ assetPack: AssetPack) -> Bool
```

## Parameters

- `assetPack`: An asset pack that’s being considered as a candidate to be downloaded.

## Return Value

Whether the asset pack should be downloaded.

## Discussion

This default implementation always returns `true`. You can override it to specify your own filtering logic.
