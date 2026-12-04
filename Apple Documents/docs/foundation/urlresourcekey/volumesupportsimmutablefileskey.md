---
title: "volumeSupportsImmutableFilesKey"
path: /documentation/foundation/urlresourcekey/volumesupportsimmutablefileskey
url: https://developer.apple.com/documentation/foundation/urlresourcekey/volumesupportsimmutablefileskey
kind: property
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# volumeSupportsImmutableFilesKey

*Type Property*

`true` if the volume supports making files immutable with the `NSURLIsUserImmutableKey` or `NSURLIsSystemImmutableKey` properties. (Read-only, value type boolean `NSNumber`).

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
static let volumeSupportsImmutableFilesKey: URLResourceKey
```

## See Also

### Volume support keys

- [`isMountTriggerKey`](ismounttriggerkey.md) — Key for determining whether the URL is a file system trigger directory, returned as a Boolean `NSNumber` object (read-only). Traversing or opening a file system trigger directory causes an attempt to mount a file system on the directory.
- [`isVolumeKey`](isvolumekey.md) — Key for determining whether the resource is the root directory of a volume, returned as a Boolean `NSNumber` object (read-only).
- [`volumeCreationDateKey`](volumecreationdatekey.md) — Key for the volume’s creation date, returned as an `NSDate` object, or `NULL` if it cannot be determined (read-only).
- [`volumeIdentifierKey`](volumeidentifierkey.md) — The unique identifier of the resource’s volume, returned as an `id` (read-only).
- [`volumeLocalizedFormatDescriptionKey`](volumelocalizedformatdescriptionkey.md) — Key for the volume’s descriptive format name, returned as an `NSString` object (read-only).
- [`volumeLocalizedNameKey`](volumelocalizednamekey.md) — The name of the volume as it should be displayed in the user interface, returned as an `NSString` object (read-only).
- [`volumeMaximumFileSizeKey`](volumemaximumfilesizekey.md) — Key for the largest file size supported by the volume in bytes, returned as a Boolean `NSNumber` object, or `nil` if it cannot be determined (read-only).
- [`volumeNameKey`](volumenamekey.md) — The name of the volume, returned as an string object.
- [`volumeResourceCountKey`](volumeresourcecountkey.md) — Key for the total number of resources on the volume, returned as an `NSNumber` object (read-only).
- [`volumeSupportsAccessPermissionsKey`](volumesupportsaccesspermissionskey.md) — `true` if the volume supports setting POSIX access permissions with the `NSURLFileSecurityKey` property. (Read-only, value type boolean `NSNumber`).
- [`volumeSupportsAdvisoryFileLockingKey`](volumesupportsadvisoryfilelockingkey.md) — Key for determining whether the volume implements whole-file advisory locks in the style of flock, along with the `O_EXLOCK` and `O_SHLOCK` flags of the open function, returned as a Boolean `NSNumber` object (read-only).
- [`volumeSupportsCasePreservedNamesKey`](volumesupportscasepreservednameskey.md) — Key for determining whether the volume supports case-preserved names, returned as a Boolean `NSNumber` object (read-only).
- [`volumeSupportsCaseSensitiveNamesKey`](volumesupportscasesensitivenameskey.md) — Key for determining whether the volume supports case-sensitive names, returned as a Boolean `NSNumber` object (read-only).
- [`volumeSupportsCompressionKey`](volumesupportscompressionkey.md) — Whether the volume supports transparent decompression of compressed files using `decmpfs`, returned as `NSNumber` containing a Boolean value (read-only).
- [`volumeSupportsExclusiveRenamingKey`](volumesupportsexclusiverenamingkey.md) — Whether the volume supports exclusive renaming using `renamex_np(2)` with the `RENAME_EXCL` option, returned as `NSNumber` containing a Boolean value (read-only).
