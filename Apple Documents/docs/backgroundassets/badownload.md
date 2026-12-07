---
title: "BADownload"
path: /documentation/backgroundassets/badownload
url: https://developer.apple.com/documentation/backgroundassets/badownload
kind: class
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# BADownload

*Class*

An object that represents an in-progress or concluded asset download.

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
class BADownload
```

## Overview

> **Note**
>
>  You don’t create instances of this object directly. Instead, use an object that inherits from [`BADownload`](badownload.md), such as [`BAURLDownload`](baurldownload.md).

## Topics

### Getting the identity

- [`identifier`](badownload/identifier.md) — The app-specific string that uniquely identifies the downloadable asset.
- [`uniqueIdentifier`](badownload/uniqueidentifier.md) — The system-provided string that uniquely identifies the download object.

### Determining the priority

- [`isEssential`](badownload/isessential.md)
- [`priority`](badownload/priority-swift.property.md) — The download’s execution priority.
- [`BADownload.Priority`](badownload/priority-swift.struct.md) — A type that determines the execution priority of a scheduled asset download.

### Getting the current state

- [`state`](badownload/state-swift.property.md) — The current state of the download.
- [`BADownload.State`](badownload/state-swift.enum.md) — Constants that indicate the state of a download.

### Downloading nonessential assets

- [`removingEssential()`](badownload/removingessential().md)

### Initializers

- [`init(coder:)`](badownload/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`BAURLDownload`](baurldownload.md) — An object that represents a remote asset to download.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Unmanaged asset downloads

- [Configuring an unmanaged Background Assets project](configuring-an-unmanaged-background-assets-project.md) — Manage and download individual assets yourself by configuring your app and extension targets.
- [Downloading essential assets in the background](downloading-essential-assets-in-the-background.md) — Fetch the assets your app requires before its first launch using an app extension and the Background Assets framework.
- [`BAManifestURL`](../bundleresources/information-property-list/bamanifesturl.md) — The location URL of the app’s manifest file that contains the names and sizes of assets.
- [`BAInitialDownloadRestrictions`](../bundleresources/information-property-list/bainitialdownloadrestrictions.md) — The restrictions that apply to the set of assets that download immediately after app installation.
- [`BAEssentialMaxInstallSize`](../bundleresources/information-property-list/baessentialmaxinstallsize.md) — The combined, maximum size of the essential assets that the system downloads before it launches your app in bytes.
- [`BAMaxInstallSize`](../bundleresources/information-property-list/bamaxinstallsize.md) — The combined, maximum size, in bytes, of the non-essential assets that download immediately after app installation.
- [`BADownloadManager`](badownloadmanager.md) — An object that manages the queue of scheduled asset downloads.
- [`BADownloaderExtension`](badownloaderextension-qwaw.md) — An interface for reacting to app life-cycle events and processing concluded asset downloads while your app isn’t running.
- [`BADownloaderExtensionConfiguration`](badownloaderextensionconfiguration.md)
- [`BAURLDownload`](baurldownload.md) — An object that represents a remote asset to download.
