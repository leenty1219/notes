---
title: "fileIdentifierKey"
path: /documentation/foundation/urlresourcekey/fileidentifierkey
url: https://developer.apple.com/documentation/foundation/urlresourcekey/fileidentifierkey
kind: property
module: Foundation
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+"
---

# fileIdentifierKey

*Type Property*

The key for the file system’s internal inode identifier for the item.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+

```swift
static let fileIdentifierKey: URLResourceKey
```

## Discussion

The value associated with this key isn’t stable for all file systems or across all mounts. Use this value sparingly and don’t persist it. You can use it, for example, to match URLs from the URL enumerator with paths from `FSEvents`.

## See Also

### File keys

- [`fileAllocatedSizeKey`](fileallocatedsizekey.md) — The key for the total allocated size on-disk for the file.
- [`fileProtectionKey`](fileprotectionkey.md) — The key for the protection level of the file.
- [`URLFileProtection`](../urlfileprotection.md) — Protection-level values for a URL resource key.
- [`fileContentIdentifierKey`](filecontentidentifierkey.md) — The key for a value that APFS assigns to identify a file’s content data stream.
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
