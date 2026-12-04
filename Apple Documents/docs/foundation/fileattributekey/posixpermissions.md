---
title: "posixPermissions"
path: /documentation/foundation/fileattributekey/posixpermissions
url: https://developer.apple.com/documentation/foundation/fileattributekey/posixpermissions
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# posixPermissions

*Type Property*

The key in a file attribute dictionary whose value indicates the file’s Posix permissions.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let posixPermissions: FileAttributeKey
```

## Discussion

The corresponding value is an [`NSNumber`](../nsnumber.md) object. Use the [`int16Value`](../nsnumber/int16value.md) method to retrieve the integer value for the permissions.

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
- [`protectionKey`](protectionkey.md) — The key in a file attribute dictionary whose value identifies the protection level for this file.
- [`referenceCount`](referencecount.md) — The key in a file attribute dictionary whose value indicates the file’s reference count.
