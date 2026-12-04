---
title: "FileManager.SearchPathDirectory"
path: /documentation/foundation/filemanager/searchpathdirectory
url: https://developer.apple.com/documentation/foundation/filemanager/searchpathdirectory
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# FileManager.SearchPathDirectory

*Enumeration*

The location of significant directories.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum SearchPathDirectory
```

## Mentioned in

- [Using the file system effectively](../using-the-file-system-effectively.md)

## Overview

Use these constants with the [`init(for:in:appropriateFor:create:)`](../url/init(for_in_appropriatefor_create_)~4ebe1a.md) initializer and the [`urls(for:in:)`](urls(for_in_)~7e07ad.md) and [`url(for:in:appropriateFor:create:)`](url(for_in_appropriatefor_create_)~976d40.md) methods of FileManager.

## Topics

### Directory Locations

- [`FileManager.SearchPathDirectory.applicationDirectory`](searchpathdirectory/applicationdirectory.md) — Supported applications (`/Applications`).
- [`FileManager.SearchPathDirectory.demoApplicationDirectory`](searchpathdirectory/demoapplicationdirectory.md) — Unsupported applications and demonstration versions.
- [`FileManager.SearchPathDirectory.developerApplicationDirectory`](searchpathdirectory/developerapplicationdirectory.md) — Developer applications (`/Developer/Applications`).
- [`FileManager.SearchPathDirectory.adminApplicationDirectory`](searchpathdirectory/adminapplicationdirectory.md) — System and network administration applications.
- [`FileManager.SearchPathDirectory.libraryDirectory`](searchpathdirectory/librarydirectory.md) — Various user-visible documentation, support, and configuration files (`/Library`).
- [`FileManager.SearchPathDirectory.developerDirectory`](searchpathdirectory/developerdirectory.md) — Developer resources (`/Developer`).
- [`FileManager.SearchPathDirectory.userDirectory`](searchpathdirectory/userdirectory.md) — User home directories (`/Users`).
- [`FileManager.SearchPathDirectory.documentationDirectory`](searchpathdirectory/documentationdirectory.md) — Documentation.
- [`FileManager.SearchPathDirectory.documentDirectory`](searchpathdirectory/documentdirectory.md) — Document directory.
- [`FileManager.SearchPathDirectory.coreServiceDirectory`](searchpathdirectory/coreservicedirectory.md) — Core services (`System/Library/CoreServices`).
- [`FileManager.SearchPathDirectory.autosavedInformationDirectory`](searchpathdirectory/autosavedinformationdirectory.md) — The user’s autosaved documents (`Library/Autosave Information`).
- [`FileManager.SearchPathDirectory.desktopDirectory`](searchpathdirectory/desktopdirectory.md) — The user’s desktop directory.
- [`FileManager.SearchPathDirectory.cachesDirectory`](searchpathdirectory/cachesdirectory.md) — Discardable cache files (`Library/Caches`).
- [`FileManager.SearchPathDirectory.applicationSupportDirectory`](searchpathdirectory/applicationsupportdirectory.md) — Application support files (`Library/Application Support`).
- [`FileManager.SearchPathDirectory.downloadsDirectory`](searchpathdirectory/downloadsdirectory.md) — The user’s downloads directory.
- [`FileManager.SearchPathDirectory.inputMethodsDirectory`](searchpathdirectory/inputmethodsdirectory.md) — Input Methods `(Library/Input Methods)`.
- [`FileManager.SearchPathDirectory.moviesDirectory`](searchpathdirectory/moviesdirectory.md) — The user’s Movies directory `(~/Movies`).
- [`FileManager.SearchPathDirectory.musicDirectory`](searchpathdirectory/musicdirectory.md) — The user’s Music directory (`~/Music`).
- [`FileManager.SearchPathDirectory.picturesDirectory`](searchpathdirectory/picturesdirectory.md) — The user’s Pictures directory (`~/Pictures`).
- [`FileManager.SearchPathDirectory.printerDescriptionDirectory`](searchpathdirectory/printerdescriptiondirectory.md) — The system’s PPDs directory (`Library/Printers/PPDs`).
- [`FileManager.SearchPathDirectory.sharedPublicDirectory`](searchpathdirectory/sharedpublicdirectory.md) — The user’s Public sharing directory (`~/Public`).
- [`FileManager.SearchPathDirectory.preferencePanesDirectory`](searchpathdirectory/preferencepanesdirectory.md) — The PreferencePanes directory for use with System Preferences (`Library/PreferencePanes`).
- [`FileManager.SearchPathDirectory.applicationScriptsDirectory`](searchpathdirectory/applicationscriptsdirectory.md) — The user scripts folder for the calling application (`~/Library/Application Scripts/<code-signing-id>`.
- [`FileManager.SearchPathDirectory.itemReplacementDirectory`](searchpathdirectory/itemreplacementdirectory.md) — The constant used to create a temporary directory.
- [`FileManager.SearchPathDirectory.allApplicationsDirectory`](searchpathdirectory/allapplicationsdirectory.md) — All directories where applications can be stored.
- [`FileManager.SearchPathDirectory.allLibrariesDirectory`](searchpathdirectory/alllibrariesdirectory.md) — All directories where resources can be stored.
- [`FileManager.SearchPathDirectory.trashDirectory`](searchpathdirectory/trashdirectory.md) — The trash directory.

### Initializers

- [`init(rawValue:)`](searchpathdirectory/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Supporting Types

- [`FileManager.DirectoryEnumerationOptions`](directoryenumerationoptions.md) — Options for enumerating the contents of directories.
- [`FileManager.SearchPathDomainMask`](searchpathdomainmask.md) — Domain constants specifying base locations to use when you search for significant directories.
- [`FileAttributeKey`](../fileattributekey.md) — Keys in dictionaries used to get and set file attributes.
- [`FileAttributeType`](../fileattributetype.md) — Values representing a file’s type attribute.
- [`FileProtectionType`](../fileprotectiontype.md) — Protection level values that can be associated with a file attribute key.
- [`URLFileProtection`](../urlfileprotection.md) — Protection-level values for a URL resource key.
