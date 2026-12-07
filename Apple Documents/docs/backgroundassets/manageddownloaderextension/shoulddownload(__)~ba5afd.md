---
title: "shouldDownload(_:)"
path: /documentation/backgroundassets/manageddownloaderextension/shoulddownload(_:)
url: https://developer.apple.com/documentation/backgroundassets/manageddownloaderextension/shoulddownload(_:)
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# shouldDownload(_:)

*Instance Method*

Determines whether to download an asset pack.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func shouldDownload(_ assetPack: AssetPack) -> Bool
```

## Parameters

- `assetPack`: An asset pack that’s being considered as a candidate to be downloaded.

## Return Value

Whether the asset pack should be downloaded.

## Mentioned in

- [Downloading Apple-hosted asset packs](../downloading-apple-hosted-asset-packs.md)

## Discussion

By default, the system automatically downloads all applicable asset packs with either “essential” or “prefetch” download policies for the current installation event type. You can optionally implement this method to filter out unwanted asset packs at runtime.

## Default Implementations

### ManagedDownloaderExtension Implementations

- [`shouldDownload(_:)`](shoulddownload(__)-7vrtd~01389a.md) — Determines whether a particular asset pack should be downloaded.
