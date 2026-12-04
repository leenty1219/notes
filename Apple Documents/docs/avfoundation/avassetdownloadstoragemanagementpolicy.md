---
title: "AVAssetDownloadStorageManagementPolicy"
path: /documentation/avfoundation/avassetdownloadstoragemanagementpolicy
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadstoragemanagementpolicy
kind: class
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# AVAssetDownloadStorageManagementPolicy

*Class*

An object that defines a policy to automatically manage the storage of downloaded assets.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
class AVAssetDownloadStorageManagementPolicy
```

## Topics

### Inspecting a policy

- [`expirationDate`](avassetdownloadstoragemanagementpolicy/expirationdate.md) — The expiration date for an asset.
- [`priority`](avassetdownloadstoragemanagementpolicy/priority.md) — The eviction priority for an asset.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVMutableAssetDownloadStorageManagementPolicy`](avmutableassetdownloadstoragemanagementpolicy.md) — A mutable object that you use to create a new storage management policy.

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
- [`AVMutableAssetDownloadStorageManagementPolicy`](avmutableassetdownloadstoragemanagementpolicy.md) — A mutable object that you use to create a new storage management policy.
