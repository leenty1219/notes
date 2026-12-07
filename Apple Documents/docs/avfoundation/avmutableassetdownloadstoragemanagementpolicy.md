---
title: "AVMutableAssetDownloadStorageManagementPolicy"
path: /documentation/avfoundation/avmutableassetdownloadstoragemanagementpolicy
url: https://developer.apple.com/documentation/avfoundation/avmutableassetdownloadstoragemanagementpolicy
kind: class
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# AVMutableAssetDownloadStorageManagementPolicy

*Class*

A mutable object that you use to create a new storage management policy.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
class AVMutableAssetDownloadStorageManagementPolicy
```

## Topics

### Managing storage

- [`expirationDate`](avmutableassetdownloadstoragemanagementpolicy/expirationdate.md) — The expiration date for an asset.
- [`priority`](avmutableassetdownloadstoragemanagementpolicy/priority.md) — The eviction priority for a downloaded asset.
- [`AVAssetDownloadedAssetEvictionPriority`](avassetdownloadedassetevictionpriority.md) — Constants that define eviction priorities for a storage management policy.

## Relationships

### Inherits From

- [`AVAssetDownloadStorageManagementPolicy`](avassetdownloadstoragemanagementpolicy.md) — An object that defines a policy to automatically manage the storage of downloaded assets.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](../foundation/nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Offline storage management

- [`AVAssetDownloadStorageManager`](avassetdownloadstoragemanager.md) — An object that manages policies to automatically purge downloaded assets.
- [`AVAssetDownloadStorageManagementPolicy`](avassetdownloadstoragemanagementpolicy.md) — An object that defines a policy to automatically manage the storage of downloaded assets.
