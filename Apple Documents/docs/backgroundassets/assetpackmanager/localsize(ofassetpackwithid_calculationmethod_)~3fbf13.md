---
title: "localSize(ofAssetPackWithID:calculationMethod:)"
path: /documentation/backgroundassets/assetpackmanager/localsize(ofassetpackwithid:calculationmethod:)
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager/localsize(ofassetpackwithid:calculationmethod:)
kind: method
module: Background Assets
platforms: "iOS 27.2+, iPadOS 27.2+, Mac Catalyst 27.2+, macOS 27.2+, tvOS 27.2+, visionOS 27.2+"
---

# localSize(ofAssetPackWithID:calculationMethod:)

*Instance Method*

Calculates a locally available asset pack’s installation size.

**Availability:** iOS 27.2+, iPadOS 27.2+, Mac Catalyst 27.2+, macOS 27.2+, tvOS 27.2+, visionOS 27.2+

```swift
func localSize(ofAssetPackWithID assetPackID: String, calculationMethod: SizeCalculationMethod) async throws -> Int64
```

## Parameters

- `assetPackID`: The asset pack’s ID.
- `calculationMethod`: The method to use to calculate the asset pack’s installation size.

## Return Value

The asset pack’s installation size in bytes.

## Discussion

This is different than the download size, which could be smaller. Calculating the size of an asset pack that contains many files can take a long time.

> **Throws**
>
> [`ManagedBackgroundAssetsError.assetPackNotFound(withID:)`](../managedbackgroundassetserror/assetpacknotfound(withid_)~97b37c.md) when no asset pack with the specified ID is available locally.
