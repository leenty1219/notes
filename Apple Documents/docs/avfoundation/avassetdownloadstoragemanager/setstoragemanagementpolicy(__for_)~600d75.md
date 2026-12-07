---
title: "setStorageManagementPolicy(_:for:)"
path: /documentation/avfoundation/avassetdownloadstoragemanager/setstoragemanagementpolicy(_:for:)
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadstoragemanager/setstoragemanagementpolicy(_:for:)
kind: method
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# setStorageManagementPolicy(_:for:)

*Instance Method*

Sets a storage policy for the downloaded asset.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
func setStorageManagementPolicy(_ storageManagementPolicy: AVAssetDownloadStorageManagementPolicy, for downloadStorageURL: URL)
```

## Parameters

- `storageManagementPolicy`: The policy to set for the downloaded asset.
- `downloadStorageURL`: The location of the downloaded asset.

## See Also

### Setting the storage policy

- [`storageManagementPolicy(for:)`](storagemanagementpolicy(for_)~f5442d.md) — Returns the storage management policy for a downloaded asset.
