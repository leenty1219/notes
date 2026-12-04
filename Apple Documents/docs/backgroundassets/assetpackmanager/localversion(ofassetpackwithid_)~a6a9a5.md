---
title: "localVersion(ofAssetPackWithID:)"
path: /documentation/backgroundassets/assetpackmanager/localversion(ofassetpackwithid:)
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/localversion(ofassetpackwithid:)
kind: method
module: Background Assets
platforms: "iOS 27.2+, iPadOS 27.2+, Mac Catalyst 27.2+, macOS 27.2+, tvOS 27.2+, visionOS 27.2+"
---

# localVersion(ofAssetPackWithID:)

*Instance Method*

Returns a locally available asset pack’s version number.

**Availability:** iOS 27.2+, iPadOS 27.2+, Mac Catalyst 27.2+, macOS 27.2+, tvOS 27.2+, visionOS 27.2+

```swift
nonisolated func localVersion(ofAssetPackWithID assetPackID: String) throws -> Int
```

## Parameters

- `assetPackID`: The asset pack’s ID.

## Return Value

The asset pack’s version number.

## Discussion

> **Throws**
>
> [`ManagedBackgroundAssetsError.assetPackNotFound(withID:)`](../managedbackgroundassetserror/assetpacknotfound(withid_)~97b37c.md) when no asset pack with the specified ID is available locally.
