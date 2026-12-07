---
title: "fileResourceIdentifierKey"
path: /documentation/foundation/urlresourcekey/fileresourceidentifierkey
url: https://developer.apple.com/documentation/foundation/urlresourcekey/fileresourceidentifierkey
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileResourceIdentifierKey

*Type Property*

The key for the resource’s unique identifier.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let fileResourceIdentifierKey: URLResourceKey
```

## Discussion

The system returns the read-only value as an `id`. You can use this identifier to determine equality between file system resources with the [`isEqual(_:)`](../../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) method. Two resources are equal if they have the same file-system path or if their paths link to the same inode on the same file system.

The value of this identifier isn’t persistent across system restarts.

## See Also

### File keys

- [`fileAllocatedSizeKey`](fileallocatedsizekey.md) — The key for the total allocated size on-disk for the file.
- [`fileProtectionKey`](fileprotectionkey.md) — The key for the protection level of the file.
- [`URLFileProtection`](../urlfileprotection.md) — Protection-level values for a URL resource key.
- [`fileContentIdentifierKey`](filecontentidentifierkey.md) — The key for a value that APFS assigns to identify a file’s content data stream.
- [`fileResourceTypeKey`](fileresourcetypekey.md) — The key for the resource’s object type.
- [`URLFileResourceType`](../urlfileresourcetype.md) — Possible values for the type of file resource.
- [`fileSecurityKey`](filesecuritykey.md) — The key for the resource’s security information.
- [`fileSizeKey`](filesizekey.md) — The key for the file’s size, in bytes.
- [`isAliasFileKey`](isaliasfilekey.md) — The key for determining whether the file is an alias.
- [`isPackageKey`](ispackagekey.md) — The key for determining whether the resource is a file package.
- [`isRegularFileKey`](isregularfilekey.md) — The key for determining whether the resource is a regular file rather than a directory or a symbolic link.
- [`isPurgeableKey`](ispurgeablekey.md) — The key for a Boolean value that indicates whether the file system can delete a file when the system needs to free space.
- [`isSparseKey`](issparsekey.md) — The key for a Boolean value that indicates whether the file has sparse regions.
- [`mayHaveExtendedAttributesKey`](mayhaveextendedattributeskey.md) — The key for a Boolean value that indicates whether the file has extended attributes.
- [`mayShareFileContentKey`](maysharefilecontentkey.md) — The key for a Boolean value that indicates whether cloned files and their original files may share data blocks.
