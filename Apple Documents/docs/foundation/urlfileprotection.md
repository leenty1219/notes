---
title: "URLFileProtection"
path: /documentation/foundation/urlfileprotection
url: https://developer.apple.com/documentation/foundation/urlfileprotection
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLFileProtection

*Structure*

Protection-level values for a URL resource key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct URLFileProtection
```

## Overview

These are values for the [`URLResourceKey`](urlresourcekey.md) key [`fileProtectionKey`](urlresourcekey/fileprotectionkey.md).

## Topics

### Creating a URL File Protection Type

- [`init(rawValue:)`](urlfileprotection/init(rawvalue_)~856649.md) — Creates a URL file protection type value.

### Protection levels

- [`complete`](urlfileprotection/complete.md) — An option that instructs the system to store the file in an encrypted format on-disk that your app can’t access for reading or writing to while the device is locked or booting.
- [`completeUnlessOpen`](urlfileprotection/completeunlessopen.md) — An option that instructs the system to store the file in an encrypted format on-disk after it closes.
- [`completeUntilFirstUserAuthentication`](urlfileprotection/completeuntilfirstuserauthentication.md) — An option that instructs the system to store the file in an encrypted format on-disk that your app can’t access until after the device boots.
- [`completeWhenUserInactive`](urlfileprotection/completewhenuserinactive.md) — An option that instructs the system to store the file in an encrypted format on-disk that your app can access only after device unlock and before expiration.
- [`none`](urlfileprotection/none.md) — An option that indicates the file has no special protections associated with it.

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
- [`FileProtectionType`](fileprotectiontype.md) — Protection level values that can be associated with a file attribute key.
