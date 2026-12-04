---
title: "fileContentIdentifier"
path: /documentation/foundation/urlresourcevalues/filecontentidentifier
url: https://developer.apple.com/documentation/foundation/urlresourcevalues/filecontentidentifier
kind: property
module: Foundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# fileContentIdentifier

*Instance Property*

A value APFS assigns that identifies a file’s content data stream.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
var fileContentIdentifier: Int64? { get }
```

## See Also

### File values

- [`documentIdentifier`](documentidentifier.md) — A value that the kernel assigns to identify a document.
- [`fileAllocatedSize`](fileallocatedsize.md) — The total allocated size on-disk for the file, in bytes.
- [`fileProtection`](fileprotection.md) — The protection level for the file.
- [`fileResourceIdentifier`](fileresourceidentifier.md) — An identifier for comparing two file system objects for equality.
- [`fileResourceType`](fileresourcetype.md) — The type of the file system object.
- [`fileSecurity`](filesecurity.md) — The file system object’s security information.
- [`fileSize`](filesize.md) — The total file size, in bytes.
- [`isPurgeable`](ispurgeable.md) — A Boolean value that indicates whether the file system can delete a file when the system needs to free space.
- [`isSparse`](issparse.md) — A Boolean value that indicates whether the file has sparse regions.
- [`mayHaveExtendedAttributes`](mayhaveextendedattributes.md) — A Boolean value that indicates the file may have extended attributes.
- [`isExecutable`](isexecutable.md) — A Boolean value that indicates whether you can execute the file resource or search a directory resource.
- [`isRegularFile`](isregularfile.md) — A Boolean value that indicates whether the resource is a regular file.
- [`mayShareFileContent`](maysharefilecontent.md) — A Boolean value that indicates whether the cloned files and their original files may share data blocks.
- [`totalFileAllocatedSize`](totalfileallocatedsize.md) — The total allocated size of the file, in bytes.
- [`totalFileSize`](totalfilesize.md) — The total displayable size of the file, in bytes.
