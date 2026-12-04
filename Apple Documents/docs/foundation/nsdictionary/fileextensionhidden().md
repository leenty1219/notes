---
title: "fileExtensionHidden()"
path: /documentation/foundation/nsdictionary/fileextensionhidden()
url: https://developer.apple.com/documentation/foundation/nsdictionary/fileextensionhidden()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileExtensionHidden()

*Instance Method*

Returns a Boolean value indicating whether the file hides its extension.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func fileExtensionHidden() -> Bool
```

## Return Value

The value associated with the [`extensionHidden`](../fileattributekey/extensionhidden.md) file attributes key, or [`false`](../../swift/false.md) if the file attributes dictionary has no entry for the key.

## See Also

### Accessing File Attributes

- [`fileSize()`](filesize().md) — Returns the file’s size, in bytes.
- [`fileType()`](filetype().md) — Returns the file type.
- [`fileCreationDate()`](filecreationdate().md) — Returns the file’s creation date.
- [`fileModificationDate()`](filemodificationdate().md) — Returns file’s modification date.
- [`filePosixPermissions()`](fileposixpermissions().md) — Returns the file’s POSIX permissions.
- [`fileOwnerAccountID()`](fileowneraccountid().md) — Returns the file’s owner account ID.
- [`fileOwnerAccountName()`](fileowneraccountname().md) — Returns the file’s owner account name.
- [`fileGroupOwnerAccountID()`](filegroupowneraccountid().md) — Returns file’s group owner account ID.
- [`fileGroupOwnerAccountName()`](filegroupowneraccountname().md) — Returns the file’s group owner account name.
- [`fileIsImmutable()`](fileisimmutable().md) — Returns a Boolean value indicating whether the file is immutable.
- [`fileIsAppendOnly()`](fileisappendonly().md) — Returns a Boolean value indicating whether the file is append only.
- [`fileSystemFileNumber()`](filesystemfilenumber().md) — Returns the filesystem file number.
- [`fileSystemNumber()`](filesystemnumber().md) — Returns the filesystem number.
- [`fileHFSTypeCode()`](filehfstypecode().md) — Returns file’s HFS type code.
- [`fileHFSCreatorCode()`](filehfscreatorcode().md) — Returns the file’s HFS creator code.
