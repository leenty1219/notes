---
title: "volumeIsRootFileSystemKey"
path: /documentation/foundation/urlresourcekey/volumeisrootfilesystemkey
url: https://developer.apple.com/documentation/foundation/urlresourcekey/volumeisrootfilesystemkey
kind: property
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# volumeIsRootFileSystemKey

*Type Property*

A key for determining whether the volume is the root file system.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
static let volumeIsRootFileSystemKey: URLResourceKey
```

## Discussion

The corresponding value is a Boolean `NSNumber` object.

## See Also

### Volume status keys

- [`volumeIsAutomountedKey`](volumeisautomountedkey.md) — A key for determining whether the volume is automounted.
- [`volumeIsBrowsableKey`](volumeisbrowsablekey.md) — A key for determining whether the volume is visible in GUI-based file-browsing environments, such as the Desktop or the Finder app.
- [`volumeIsEjectableKey`](volumeisejectablekey.md) — A key for determining whether the volume is ejectable from the drive mechanism under software control.
- [`volumeIsEncryptedKey`](volumeisencryptedkey.md) — A key for determining whether the volume is encrypted.
- [`volumeIsInternalKey`](volumeisinternalkey.md) — A key for determining whether the volume is connected to an internal bus.
- [`volumeIsJournalingKey`](volumeisjournalingkey.md) — A key for determining whether the volume is currently journaling.
- [`volumeIsLocalKey`](volumeislocalkey.md) — A key for determining whether the volume is on a local device.
- [`volumeIsReadOnlyKey`](volumeisreadonlykey.md) — A key for determining whether the volume is read-only.
- [`volumeIsRemovableKey`](volumeisremovablekey.md) — A key for determining whether the volume is removable from the drive mechanism.
- [`volumeSupportsFileProtectionKey`](volumesupportsfileprotectionkey.md) — A Boolean value that indicates the volume supports data protection for files.
- [`volumeTypeNameKey`](volumetypenamekey.md) — The key for the name of the file system type.
- [`volumeSubtypeKey`](volumesubtypekey.md) — The key for the file system subtype value.
- [`volumeMountFromLocationKey`](volumemountfromlocationkey.md) — The key for the volume mounted-from location.
