---
title: "FileAttributeType"
path: /documentation/foundation/fileattributetype
url: https://developer.apple.com/documentation/foundation/fileattributetype
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# FileAttributeType

*Structure*

Values representing a file’s type attribute.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct FileAttributeType
```

## Discussion

These strings are the possible values for the [`type`](fileattributekey/type.md) attribute key contained in the dictionary object returned by [`attributesOfItem(atPath:)`](filemanager/attributesofitem(atpath_)~9cff63.md).

## Topics

### Creating a File Attribute Type

- [`init(rawValue:)`](fileattributetype/init(rawvalue_)~856649.md) — Creates a file attribute type value.

### Accessing File Type Attributes

- [`typeBlockSpecial`](fileattributetype/typeblockspecial.md) — A block special file.
- [`typeCharacterSpecial`](fileattributetype/typecharacterspecial.md) — A character special file.
- [`typeDirectory`](fileattributetype/typedirectory.md) — A directory.
- [`typeRegular`](fileattributetype/typeregular.md) — A regular file.
- [`typeSocket`](fileattributetype/typesocket.md) — A socket.
- [`typeSymbolicLink`](fileattributetype/typesymboliclink.md) — A symbolic link.
- [`typeUnknown`](fileattributetype/typeunknown.md) — A file whose type is unknown.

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
- [`FileAttributeKey`](fileattributekey.md) — Keys in dictionaries used to get and set file attributes.
- [`FileProtectionType`](fileprotectiontype.md) — Protection level values that can be associated with a file attribute key.
- [`URLFileProtection`](urlfileprotection.md) — Protection-level values for a URL resource key.
