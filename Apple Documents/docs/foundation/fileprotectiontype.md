---
title: "FileProtectionType"
path: /documentation/foundation/fileprotectiontype
url: https://developer.apple.com/documentation/foundation/fileprotectiontype
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# FileProtectionType

*Structure*

Protection level values that can be associated with a file attribute key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct FileProtectionType
```

## Overview

These values are associated with the [`protectionKey`](fileattributekey/protectionkey.md) key.

## Topics

### Creating a File Protection Type

- [`init(rawValue:)`](fileprotectiontype/init(rawvalue_)~856649.md) — Creates a file protection type value.

### Working with Protection Levels

- [`complete`](fileprotectiontype/complete.md) — The file is stored in an encrypted format on disk and cannot be read from or written to while the device is locked or booting.
- [`completeUnlessOpen`](fileprotectiontype/completeunlessopen.md) — The file is stored in an encrypted format on disk after it is closed.
- [`completeUntilFirstUserAuthentication`](fileprotectiontype/completeuntilfirstuserauthentication.md) — The file is stored in an encrypted format on disk and cannot be accessed until after the device has booted.
- [`none`](fileprotectiontype/none.md) — The file has no special protections associated with it.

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
- [`FileAttributeType`](fileattributetype.md) — Values representing a file’s type attribute.
- [`URLFileProtection`](urlfileprotection.md) — Protection-level values for a URL resource key.
