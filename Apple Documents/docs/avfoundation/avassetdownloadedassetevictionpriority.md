---
title: "AVAssetDownloadedAssetEvictionPriority"
path: /documentation/avfoundation/avassetdownloadedassetevictionpriority
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadedassetevictionpriority
kind: struct
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# AVAssetDownloadedAssetEvictionPriority

*Structure*

Constants that define eviction priorities for a storage management policy.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
struct AVAssetDownloadedAssetEvictionPriority
```

## Topics

### Eviction priorities

- [`default`](avassetdownloadedassetevictionpriority/default.md) — The default eviction priority.
- [`important`](avassetdownloadedassetevictionpriority/important.md) — An eviction priority that indicates that this asset is important and the system should evict lower-priority assets first.

### Initializers

- [`init(rawValue:)`](avassetdownloadedassetevictionpriority/init(rawvalue_)~856649.md) — Creates an eviction priority with a string.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing storage

- [`expirationDate`](avmutableassetdownloadstoragemanagementpolicy/expirationdate.md) — The expiration date for an asset.
- [`priority`](avmutableassetdownloadstoragemanagementpolicy/priority.md) — The eviction priority for a downloaded asset.
