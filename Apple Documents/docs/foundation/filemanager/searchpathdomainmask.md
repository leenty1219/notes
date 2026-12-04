---
title: "FileManager.SearchPathDomainMask"
path: /documentation/foundation/filemanager/searchpathdomainmask
url: https://developer.apple.com/documentation/foundation/filemanager/searchpathdomainmask
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# FileManager.SearchPathDomainMask

*Structure*

Domain constants specifying base locations to use when you search for significant directories.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct SearchPathDomainMask
```

## Overview

These constants are used by the [`urls(for:in:)`](urls(for_in_)~7e07ad.md) and [`url(for:in:appropriateFor:create:)`](url(for_in_appropriatefor_create_)~976d40.md) methods of FileManager.

## Topics

### Creating a Search Path Domain Mask

- [`init(rawValue:)`](searchpathdomainmask/init(rawvalue_)~856649.md) — Creates a search path domain mask.

### Specifying Search Path Domains

- [`userDomainMask`](searchpathdomainmask/userdomainmask.md) — The user’s home directory—the place to install user’s personal items (`~`).
- [`localDomainMask`](searchpathdomainmask/localdomainmask.md) — The place to install items available to everyone on this machine.
- [`networkDomainMask`](searchpathdomainmask/networkdomainmask.md) — The place to install items available on the network (`/Network`).
- [`systemDomainMask`](searchpathdomainmask/systemdomainmask.md) — A directory for system files provided by Apple (`/System`) .
- [`allDomainsMask`](searchpathdomainmask/alldomainsmask.md) — All domains.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Supporting Types

- [`FileManager.DirectoryEnumerationOptions`](directoryenumerationoptions.md) — Options for enumerating the contents of directories.
- [`FileManager.SearchPathDirectory`](searchpathdirectory.md) — The location of significant directories.
- [`FileAttributeKey`](../fileattributekey.md) — Keys in dictionaries used to get and set file attributes.
- [`FileAttributeType`](../fileattributetype.md) — Values representing a file’s type attribute.
- [`FileProtectionType`](../fileprotectiontype.md) — Protection level values that can be associated with a file attribute key.
- [`URLFileProtection`](../urlfileprotection.md) — Protection-level values for a URL resource key.
