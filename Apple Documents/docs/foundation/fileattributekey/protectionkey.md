---
title: "protectionKey"
path: /documentation/foundation/fileattributekey/protectionkey
url: https://developer.apple.com/documentation/foundation/fileattributekey/protectionkey
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# protectionKey

*Type Property*

The key in a file attribute dictionary whose value identifies the protection level for this file.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let protectionKey: FileAttributeKey
```

## Discussion

The corresponding value is an [`NSString`](../nsstring.md) value. For a list of possible values, see `File Protection Values`.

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
- [`referenceCount`](referencecount.md) — The key in a file attribute dictionary whose value indicates the file’s reference count.
