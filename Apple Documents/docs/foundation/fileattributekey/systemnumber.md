---
title: "systemNumber"
path: /documentation/foundation/fileattributekey/systemnumber
url: https://developer.apple.com/documentation/foundation/fileattributekey/systemnumber
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# systemNumber

*Type Property*

The key in a file system attribute dictionary whose value indicates the filesystem number of the file system.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let systemNumber: FileAttributeKey
```

## Discussion

The corresponding value is an [`NSNumber`](../nsnumber.md) object that specifies the filesystem number of the file system. The value corresponds to the value of `st_dev`, as returned by `stat`(2).

## See Also

### Accessing File Attributes

- [`appendOnly`](appendonly.md) — The key in a file attribute dictionary whose value indicates whether the file is read-only.
- [`busy`](busy.md) — The key in a file attribute dictionary whose value indicates whether the file is busy.
- [`creationDate`](creationdate.md) — The key in a file attribute dictionary whose value indicates the file’s creation date.
- [`deviceIdentifier`](deviceidentifier.md) — The key in a file attribute dictionary whose value indicates the identifier for the device on which the file resides.
- [`extensionHidden`](extensionhidden.md) — The key in a file attribute dictionary whose value indicates whether the file’s extension is hidden.
- [`groupOwnerAccountID`](groupowneraccountid.md) — The key in a file attribute dictionary whose value indicates the file’s group ID.
- [`groupOwnerAccountName`](groupowneraccountname.md) — The key in a file attribute dictionary whose value indicates the group name of the file’s owner.
- [`hfsCreatorCode`](hfscreatorcode.md) — The key in a file attribute dictionary whose value indicates the file’s HFS creator code.
- [`hfsTypeCode`](hfstypecode.md) — The key in a file attribute dictionary whose value indicates the file’s HFS type code.
- [`immutable`](immutable.md) — The key in a file attribute dictionary whose value indicates whether the file is mutable.
- [`modificationDate`](modificationdate.md) — The key in a file attribute dictionary whose value indicates the file’s last modified date.
- [`ownerAccountID`](owneraccountid.md) — The key in a file attribute dictionary whose value indicates the file’s owner’s account ID.
- [`ownerAccountName`](owneraccountname.md) — The key in a file attribute dictionary whose value indicates the name of the file’s owner.
- [`posixPermissions`](posixpermissions.md) — The key in a file attribute dictionary whose value indicates the file’s Posix permissions.
- [`protectionKey`](protectionkey.md) — The key in a file attribute dictionary whose value identifies the protection level for this file.
