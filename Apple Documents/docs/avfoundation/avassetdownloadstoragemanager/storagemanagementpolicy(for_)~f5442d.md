---
title: "storageManagementPolicy(for:)"
path: /documentation/avfoundation/avassetdownloadstoragemanager/storagemanagementpolicy(for:)
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadstoragemanager/storagemanagementpolicy(for:)
kind: method
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# storageManagementPolicy(for:)

*Instance Method*

Returns the storage management policy for a downloaded asset.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
func storageManagementPolicy(for downloadStorageURL: URL) -> AVAssetDownloadStorageManagementPolicy?
```

## Parameters

- `downloadStorageURL`: The location of the downloaded asset.

## Return Value

The storage management policy for the asset, or `nil` if one isn’t set.

## See Also

### Setting the storage policy

- [`setStorageManagementPolicy(_:for:)`](setstoragemanagementpolicy(__for_)~600d75.md) — Sets a storage policy for the downloaded asset.
