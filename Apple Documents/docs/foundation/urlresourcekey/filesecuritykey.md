---
title: "fileSecurityKey"
path: /documentation/foundation/urlresourcekey/filesecuritykey
url: https://developer.apple.com/documentation/foundation/urlresourcekey/filesecuritykey
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileSecurityKey

*Type Property*

The key for the resource’s security information.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let fileSecurityKey: URLResourceKey
```

## Discussion

The system returns the read-write value as an [`NSFileSecurity`](../nsfilesecurity.md) object.

## See Also

### File keys

- [`fileAllocatedSizeKey`](fileallocatedsizekey.md) — The key for the total allocated size on-disk for the file.
- [`fileProtectionKey`](fileprotectionkey.md) — The key for the protection level of the file.
- [`URLFileProtection`](../urlfileprotection.md) — Protection-level values for a URL resource key.
- [`fileContentIdentifierKey`](filecontentidentifierkey.md) — The key for a value that APFS assigns to identify a file’s content data stream.
- [`fileResourceIdentifierKey`](fileresourceidentifierkey.md) — The key for the resource’s unique identifier.
- [`fileResourceTypeKey`](fileresourcetypekey.md) — The key for the resource’s object type.
- [`URLFileResourceType`](../urlfileresourcetype.md) — Possible values for the type of file resource.
- [`fileSizeKey`](filesizekey.md) — The key for the file’s size, in bytes.
- [`isAliasFileKey`](isaliasfilekey.md) — The key for determining whether the file is an alias.
- [`isPackageKey`](ispackagekey.md) — The key for determining whether the resource is a file package.
- [`isRegularFileKey`](isregularfilekey.md) — The key for determining whether the resource is a regular file rather than a directory or a symbolic link.
- [`isPurgeableKey`](ispurgeablekey.md) — The key for a Boolean value that indicates whether the file system can delete a file when the system needs to free space.
- [`isSparseKey`](issparsekey.md) — The key for a Boolean value that indicates whether the file has sparse regions.
- [`mayHaveExtendedAttributesKey`](mayhaveextendedattributeskey.md) — The key for a Boolean value that indicates whether the file has extended attributes.
- [`mayShareFileContentKey`](maysharefilecontentkey.md) — The key for a Boolean value that indicates whether cloned files and their original files may share data blocks.
