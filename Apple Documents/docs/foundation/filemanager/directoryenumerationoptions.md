---
title: "FileManager.DirectoryEnumerationOptions"
path: /documentation/foundation/filemanager/directoryenumerationoptions
url: https://developer.apple.com/documentation/foundation/filemanager/directoryenumerationoptions
kind: struct
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# FileManager.DirectoryEnumerationOptions

*Structure*

Options for enumerating the contents of directories.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct DirectoryEnumerationOptions
```

## Overview

These options are used with the [`contentsOfDirectory(at:includingPropertiesForKeys:options:)`](contentsofdirectory(at_includingpropertiesforkeys_options_)~4ccfb3.md) method.

## Topics

### Creating a Directory Enumeration Options Value

- [`init(rawValue:)`](directoryenumerationoptions/init(rawvalue_)~856649.md) — Creates a directory enumeration options value.

### Directory Enumeration Options

- [`skipsSubdirectoryDescendants`](directoryenumerationoptions/skipssubdirectorydescendants.md) — An option to perform a shallow enumeration that doesn’t descend into directories.
- [`skipsPackageDescendants`](directoryenumerationoptions/skipspackagedescendants.md) — An option to treat packages like files and not descend into their contents.
- [`skipsHiddenFiles`](directoryenumerationoptions/skipshiddenfiles.md) — An option to skip hidden files.

### Type Properties

- [`includesDirectoriesPostOrder`](directoryenumerationoptions/includesdirectoriespostorder.md) — An option to skip hidden files.
- [`producesRelativePathURLs`](directoryenumerationoptions/producesrelativepathurls.md) — An option to skip hidden files.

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

- [`FileManager.SearchPathDirectory`](searchpathdirectory.md) — The location of significant directories.
- [`FileManager.SearchPathDomainMask`](searchpathdomainmask.md) — Domain constants specifying base locations to use when you search for significant directories.
- [`FileAttributeKey`](../fileattributekey.md) — Keys in dictionaries used to get and set file attributes.
- [`FileAttributeType`](../fileattributetype.md) — Values representing a file’s type attribute.
- [`FileProtectionType`](../fileprotectiontype.md) — Protection level values that can be associated with a file attribute key.
- [`URLFileProtection`](../urlfileprotection.md) — Protection-level values for a URL resource key.
