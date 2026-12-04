---
title: "BADownloaderExtension"
path: /documentation/backgroundassets/badownloaderextension-zuvm
url: https://developer.apple.com/documentation/backgroundassets/badownloaderextension-zuvm
kind: protocol
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# BADownloaderExtension

*Protocol*

An interface for reacting to app life-cycle events and processing concluded asset downloads while your app isn’t running.

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```occ
@protocol BADownloaderExtension <NSObject>
```

## Topics

### Processing downloads

- [`backgroundDownload:didReceiveChallenge:completionHandler:`](badownloaderextension-zuvm/backgrounddownload_didreceivechallenge_completionhandler_~634e42.md)
- [`backgroundDownload:finishedWithFileURL:`](badownloaderextension-zuvm/backgrounddownload_finishedwithfileurl_~e6894d.md)
- [`backgroundDownload:failedWithError:`](badownloaderextension-zuvm/backgrounddownload_failedwitherror_~64fe9e.md)

### Checking for asset updates

- [`downloadsForRequest:manifestURL:extensionInfo:`](badownloaderextension-zuvm/downloadsforrequest_manifesturl_extensioninfo_~84840f.md)
- [`BAContentRequest`](bacontentrequest.md) — A type that indicates the purpose of a content download request.
- [`BAAppExtensionInfo`](baappextensioninfo.md)

### Reacting to extension events

- [`extensionWillTerminate`](badownloaderextension-zuvm/extensionwillterminate.md) — Informs the extension that its allotted execution time is over and the system is about to stop the process. *(deprecated)*

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Inherited By

- [`BAManagedDownloaderExtension`](bamanageddownloaderextension.md) — An application extension that uses the system implementation to schedule asset-pack downloads automatically.

## See Also

### Unmanaged asset downloads

- [Configuring an unmanaged Background Assets project](configuring-an-unmanaged-background-assets-project.md) — Manage and download individual assets yourself by configuring your app and extension targets.
- [`BAManifestURL`](../bundleresources/information-property-list/bamanifesturl.md) — The location URL of the app’s manifest file that contains the names and sizes of assets.
- [`BAInitialDownloadRestrictions`](../bundleresources/information-property-list/bainitialdownloadrestrictions.md) — The restrictions that apply to the set of assets that download immediately after app installation.
- [`BAEssentialMaxInstallSize`](../bundleresources/information-property-list/baessentialmaxinstallsize.md) — The combined, maximum size of the essential assets that the system downloads before it launches your app in bytes.
- [`BAMaxInstallSize`](../bundleresources/information-property-list/bamaxinstallsize.md) — The combined, maximum size, in bytes, of the non-essential assets that download immediately after app installation.
- [`BADownloadManager`](badownloadmanager.md) — An object that manages the queue of scheduled asset downloads.
- [`BAURLDownload`](baurldownload.md) — An object that represents a remote asset to download.
- [`BADownload`](badownload.md) — An object that represents an in-progress or concluded asset download.
