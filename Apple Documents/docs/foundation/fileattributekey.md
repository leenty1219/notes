---
title: "FileAttributeKey"
path: /documentation/foundation/fileattributekey
url: https://developer.apple.com/documentation/foundation/fileattributekey
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# FileAttributeKey

*Structure*

Keys in dictionaries used to get and set file attributes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct FileAttributeKey
```

## Discussion

These keys are used with the methods listed in the Getting and Setting Attributes topic of [`FileManager`](filemanager.md).

## Topics

### Creating a File Attribute Key

- [`init(_:)`](fileattributekey/init(__)~00a2b9.md) — Creates a file attribute key from a string.
- [`init(rawValue:)`](fileattributekey/init(rawvalue_)~856649.md) — Creates a file attribute key from a raw value string.

### Accessing File Attributes

- [`appendOnly`](fileattributekey/appendonly.md) — The key in a file attribute dictionary whose value indicates whether the file is read-only.
- [`busy`](fileattributekey/busy.md) — The key in a file attribute dictionary whose value indicates whether the file is busy.
- [`creationDate`](fileattributekey/creationdate.md) — The key in a file attribute dictionary whose value indicates the file’s creation date.
- [`deviceIdentifier`](fileattributekey/deviceidentifier.md) — The key in a file attribute dictionary whose value indicates the identifier for the device on which the file resides.
- [`extensionHidden`](fileattributekey/extensionhidden.md) — The key in a file attribute dictionary whose value indicates whether the file’s extension is hidden.
- [`groupOwnerAccountID`](fileattributekey/groupowneraccountid.md) — The key in a file attribute dictionary whose value indicates the file’s group ID.
- [`groupOwnerAccountName`](fileattributekey/groupowneraccountname.md) — The key in a file attribute dictionary whose value indicates the group name of the file’s owner.
- [`hfsCreatorCode`](fileattributekey/hfscreatorcode.md) — The key in a file attribute dictionary whose value indicates the file’s HFS creator code.
- [`hfsTypeCode`](fileattributekey/hfstypecode.md) — The key in a file attribute dictionary whose value indicates the file’s HFS type code.
- [`immutable`](fileattributekey/immutable.md) — The key in a file attribute dictionary whose value indicates whether the file is mutable.
- [`modificationDate`](fileattributekey/modificationdate.md) — The key in a file attribute dictionary whose value indicates the file’s last modified date.
- [`ownerAccountID`](fileattributekey/owneraccountid.md) — The key in a file attribute dictionary whose value indicates the file’s owner’s account ID.
- [`ownerAccountName`](fileattributekey/owneraccountname.md) — The key in a file attribute dictionary whose value indicates the name of the file’s owner.
- [`posixPermissions`](fileattributekey/posixpermissions.md) — The key in a file attribute dictionary whose value indicates the file’s Posix permissions.
- [`protectionKey`](fileattributekey/protectionkey.md) — The key in a file attribute dictionary whose value identifies the protection level for this file.
- [`referenceCount`](fileattributekey/referencecount.md) — The key in a file attribute dictionary whose value indicates the file’s reference count.
- [`size`](fileattributekey/size.md) — The key in a file attribute dictionary whose value indicates the file’s size in bytes.
- [`systemFileNumber`](fileattributekey/systemfilenumber.md) — The key in a file attribute dictionary whose value indicates the file’s filesystem file number.
- [`systemFreeNodes`](fileattributekey/systemfreenodes.md) — The key in a file system attribute dictionary whose value indicates the number of free nodes in the file system.
- [`systemFreeSize`](fileattributekey/systemfreesize.md) — The key in a file system attribute dictionary whose value indicates the amount of free space on the file system.
- [`systemNodes`](fileattributekey/systemnodes.md) — The key in a file system attribute dictionary whose value indicates the number of nodes in the file system.
- [`systemNumber`](fileattributekey/systemnumber.md) — The key in a file system attribute dictionary whose value indicates the filesystem number of the file system.
- [`systemSize`](fileattributekey/systemsize.md) — The key in a file system attribute dictionary whose value indicates the size of the file system.
- [`type`](fileattributekey/type.md) — The key in a file attribute dictionary whose value indicates the file’s type.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Supporting Types

- [`FileManager.DirectoryEnumerationOptions`](filemanager/directoryenumerationoptions.md) — Options for enumerating the contents of directories.
- [`FileManager.SearchPathDirectory`](filemanager/searchpathdirectory.md) — The location of significant directories.
- [`FileManager.SearchPathDomainMask`](filemanager/searchpathdomainmask.md) — Domain constants specifying base locations to use when you search for significant directories.
- [`FileAttributeType`](fileattributetype.md) — Values representing a file’s type attribute.
- [`FileProtectionType`](fileprotectiontype.md) — Protection level values that can be associated with a file attribute key.
- [`URLFileProtection`](urlfileprotection.md) — Protection-level values for a URL resource key.
