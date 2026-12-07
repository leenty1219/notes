---
title: "BADownloaderExtensionConfiguration"
path: /documentation/backgroundassets/badownloaderextensionconfiguration
url: https://developer.apple.com/documentation/backgroundassets/badownloaderextensionconfiguration
kind: protocol
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# BADownloaderExtensionConfiguration

*Protocol*

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
@MainActor @preconcurrency protocol BADownloaderExtensionConfiguration : AppExtensionConfiguration
```

## Relationships

### Inherits From

- [`AppExtensionConfiguration`](../extensionfoundation/appextensionconfiguration.md) — An interface you use to configure the XPC connection in your app extension.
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
- [`BAURLDownload`](baurldownload.md) — An object that represents a remote asset to download.
- [`BADownload`](badownload.md) — An object that represents an in-progress or concluded asset download.
