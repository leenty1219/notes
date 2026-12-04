---
title: "AVAssetDownloadStorageManager"
path: /documentation/avfoundation/avassetdownloadstoragemanager
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadstoragemanager
kind: class
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# AVAssetDownloadStorageManager

*Class*

An object that manages policies to automatically purge downloaded assets.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
class AVAssetDownloadStorageManager
```

## Topics

### Accessing the shared manager

- [`shared()`](avassetdownloadstoragemanager/shared().md) — Returns the shared storage manager instance.

### Setting the storage policy

- [`storageManagementPolicy(for:)`](avassetdownloadstoragemanager/storagemanagementpolicy(for_)~f5442d.md) — Returns the storage management policy for a downloaded asset.
- [`setStorageManagementPolicy(_:for:)`](avassetdownloadstoragemanager/setstoragemanagementpolicy(__for_)~600d75.md) — Sets a storage policy for the downloaded asset.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Offline storage management

- [`AVAssetDownloadStorageManagementPolicy`](avassetdownloadstoragemanagementpolicy.md) — An object that defines a policy to automatically manage the storage of downloaded assets.
- [`AVMutableAssetDownloadStorageManagementPolicy`](avmutableassetdownloadstoragemanagementpolicy.md) — A mutable object that you use to create a new storage management policy.
