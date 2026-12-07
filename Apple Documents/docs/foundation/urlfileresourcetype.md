---
title: "URLFileResourceType"
path: /documentation/foundation/urlfileresourcetype
url: https://developer.apple.com/documentation/foundation/urlfileresourcetype
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLFileResourceType

*Structure*

Possible values for the type of file resource.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct URLFileResourceType
```

## Topics

### Creating a File Resource Type Instance

- [`init(rawValue:)`](urlfileresourcetype/init(rawvalue_)~856649.md) — Creates a file resource type from the provided constant string.

### Constants

- [`namedPipe`](urlfileresourcetype/namedpipe.md) — The resource is a named pipe.
- [`characterSpecial`](urlfileresourcetype/characterspecial.md) — The resource is a character special file.
- [`directory`](urlfileresourcetype/directory.md) — The resource is a directory.
- [`blockSpecial`](urlfileresourcetype/blockspecial.md) — The resource is a block special file.
- [`regular`](urlfileresourcetype/regular.md) — The resource is a regular file.
- [`symbolicLink`](urlfileresourcetype/symboliclink.md) — The resource is a symbolic link.
- [`socket`](urlfileresourcetype/socket.md) — The resource is a socket.
- [`unknown`](urlfileresourcetype/unknown.md) — The resource’s type is unknown.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### File keys

- [`fileAllocatedSizeKey`](urlresourcekey/fileallocatedsizekey.md) — The key for the total allocated size on-disk for the file.
- [`fileProtectionKey`](urlresourcekey/fileprotectionkey.md) — The key for the protection level of the file.
- [`URLFileProtection`](urlfileprotection.md) — Protection-level values for a URL resource key.
- [`fileContentIdentifierKey`](urlresourcekey/filecontentidentifierkey.md) — The key for a value that APFS assigns to identify a file’s content data stream.
- [`fileResourceIdentifierKey`](urlresourcekey/fileresourceidentifierkey.md) — The key for the resource’s unique identifier.
- [`fileResourceTypeKey`](urlresourcekey/fileresourcetypekey.md) — The key for the resource’s object type.
- [`fileSecurityKey`](urlresourcekey/filesecuritykey.md) — The key for the resource’s security information.
- [`fileSizeKey`](urlresourcekey/filesizekey.md) — The key for the file’s size, in bytes.
- [`isAliasFileKey`](urlresourcekey/isaliasfilekey.md) — The key for determining whether the file is an alias.
- [`isPackageKey`](urlresourcekey/ispackagekey.md) — The key for determining whether the resource is a file package.
- [`isRegularFileKey`](urlresourcekey/isregularfilekey.md) — The key for determining whether the resource is a regular file rather than a directory or a symbolic link.
- [`isPurgeableKey`](urlresourcekey/ispurgeablekey.md) — The key for a Boolean value that indicates whether the file system can delete a file when the system needs to free space.
- [`isSparseKey`](urlresourcekey/issparsekey.md) — The key for a Boolean value that indicates whether the file has sparse regions.
- [`mayHaveExtendedAttributesKey`](urlresourcekey/mayhaveextendedattributeskey.md) — The key for a Boolean value that indicates whether the file has extended attributes.
- [`mayShareFileContentKey`](urlresourcekey/maysharefilecontentkey.md) — The key for a Boolean value that indicates whether cloned files and their original files may share data blocks.
