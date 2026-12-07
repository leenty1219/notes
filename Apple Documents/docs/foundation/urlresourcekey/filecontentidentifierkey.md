---
title: "fileContentIdentifierKey"
path: /documentation/foundation/urlresourcekey/filecontentidentifierkey
url: https://developer.apple.com/documentation/foundation/urlresourcekey/filecontentidentifierkey
kind: property
module: Foundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# fileContentIdentifierKey

*Type Property*

The key for a value that APFS assigns to identify a file’s content data stream.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
static let fileContentIdentifierKey: URLResourceKey
```

## Discussion

APFS allows only cloned files and their originals to have the same identifier.

## See Also

### File keys

- [`fileAllocatedSizeKey`](fileallocatedsizekey.md) — The key for the total allocated size on-disk for the file.
- [`fileProtectionKey`](fileprotectionkey.md) — The key for the protection level of the file.
- [`URLFileProtection`](../urlfileprotection.md) — Protection-level values for a URL resource key.
- [`fileResourceIdentifierKey`](fileresourceidentifierkey.md) — The key for the resource’s unique identifier.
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
