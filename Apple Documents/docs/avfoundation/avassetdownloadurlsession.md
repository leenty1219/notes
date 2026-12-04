---
title: "AVAssetDownloadURLSession"
path: /documentation/avfoundation/avassetdownloadurlsession
url: https://developer.apple.com/documentation/avfoundation/avassetdownloadurlsession
kind: class
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 10.0+"
---

# AVAssetDownloadURLSession

*Class*

A URL session that creates and manages asset download tasks.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 10.0+

```swift
class AVAssetDownloadURLSession
```

## Overview

Create an [`AVAssetDownloadURLSession`](avassetdownloadurlsession.md) by calling [`init(configuration:assetDownloadDelegate:delegateQueue:)`](avassetdownloadurlsession/init(configuration_assetdownloaddelegate_delegatequeue_)~4abdcf.md) with a background [`URLSessionConfiguration`](../foundation/urlsessionconfiguration.md). The background configuration supports reliable downloading while the app is in a suspended state.

> **Important**
>
> The standard doc://com.apple.documentation/documentation/foundation/nsurlsession initializers and task-creation methods are unavailable on this class. Use [`init(configuration:assetDownloadDelegate:delegateQueue:)`](avassetdownloadurlsession/init(configuration_assetdownloaddelegate_delegatequeue_)~4abdcf.md) to create a session and [`makeAssetDownloadTask(downloadConfiguration:)`](avassetdownloadurlsession/makeassetdownloadtask(downloadconfiguration_)~317a12.md) to create download tasks.

Background sessions persist across app launches. The system manages downloads out-of-process so they continue while your app is in a suspended state. If the system terminates your app while downloads are in progress, it relaunches the app and calls [`application(_:handleEventsForBackgroundURLSession:completionHandler:)`](../uikit/uiapplicationdelegate/application(__handleeventsforbackgroundurlsession_completionhandler_)~db3312.md) with the session identifier. Recreate the [`AVAssetDownloadURLSession`](avassetdownloadurlsession.md) using the same background configuration identifier to reconnect to the running session and receive pending delegate callbacks. Call the provided completion handler after all callbacks finish. If a person force-quits your app, the system cancels all active downloads and doesn’t relaunch the app.

Mark the background session configuration as discretionary to let the system defer downloads until network and battery conditions are favorable. You can only start a non-discretionary download task while your app is in the foreground. Reserve non-discretionary sessions for downloads that a person explicitly starts. Use a discretionary session for opportunistic downloads that happen without a person’s direct involvement.

Assign an [`AVAssetDownloadDelegate`](avassetdownloaddelegate.md) to the session to receive download progress, media-selection resolution, and completion callbacks for every download task the session creates.

## Topics

### Creating a download session

- [`init(configuration:assetDownloadDelegate:delegateQueue:)`](avassetdownloadurlsession/init(configuration_assetdownloaddelegate_delegatequeue_)~4abdcf.md) — Creates a URL session to download assets.
- [`AVAssetDownloadDelegate`](avassetdownloaddelegate.md) — A protocol that defines the methods to implement to respond to asset-download events.

### Creating download tasks

- [`makeAssetDownloadTask(downloadConfiguration:)`](avassetdownloadurlsession/makeassetdownloadtask(downloadconfiguration_)~317a12.md) — Creates a download task that uses the specified configuration.
- [`AVAssetDownloadConfiguration`](avassetdownloadconfiguration.md) — An object that provides the configuration for a download task.
- [`makeAssetDownloadTask(asset:assetTitle:assetArtworkData:options:)`](avassetdownloadurlsession/makeassetdownloadtask(asset_assettitle_assetartworkdata_options_)~184b57.md) — Creates a download task to download the asset. *(deprecated)*
- [`aggregateAssetDownloadTask(with:mediaSelections:assetTitle:assetArtworkData:options:)`](avassetdownloadurlsession/aggregateassetdownloadtask(with_mediaselections_assettitle_assetartworkdata_options_)~5f7288.md) — Creates a download task to download the asset and media selections. *(deprecated)*
- [`makeAssetDownloadTask(asset:destinationURL:options:)`](avassetdownloadurlsession/makeassetdownloadtask(asset_destinationurl_options_)~a44b94.md) — Creates a download task to download the asset to the indicated location. *(deprecated)*

### Download option keys

- [`AVAssetDownloadTaskMinimumRequiredMediaBitrateKey`](avassetdownloadtaskminimumrequiredmediabitratekey.md) — A key that indicates the minimum bit rate of the variant to download. *(deprecated)*
- [`AVAssetDownloadTaskMinimumRequiredPresentationSizeKey`](avassetdownloadtaskminimumrequiredpresentationsizekey.md) — A key that indicates the minimum presentation size of the variant to download. *(deprecated)*
- [`AVAssetDownloadTaskMediaSelectionKey`](avassetdownloadtaskmediaselectionkey.md) — A key that indicates which media selection to download. *(deprecated)*
- [`AVAssetDownloadTaskMediaSelectionPrefersMultichannelKey`](avassetdownloadtaskmediaselectionprefersmultichannelkey.md) — A key that indicates whether the task downloads media selections with support for multichannel playback, when available. *(deprecated)*
- [`AVAssetDownloadTaskPrefersHDRKey`](avassetdownloadtaskprefershdrkey.md) — A key that indicates whether the task downloads HDR instead of SDR video, when available. *(deprecated)*
- [`AVAssetDownloadTaskPrefersLosslessAudioKey`](avassetdownloadtaskpreferslosslessaudiokey.md) — A key that indicates whether the task downloads media selections in lossless audio format, when available. *(deprecated)*

## Relationships

### Inherits From

- [`URLSession`](../foundation/urlsession.md) — An object that coordinates a group of related, network data transfer tasks.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Asset downloading

- [Using AVFoundation to play and persist HTTP live streams](using-avfoundation-to-play-and-persist-http-live-streams.md) — Play HTTP Live Streams and persist streams on disk for offline playback using AVFoundation.
- [`AVAssetDownloadTask`](avassetdownloadtask.md) — A URL session task that downloads a remote asset to the device for offline playback.
- [`AVAggregateAssetDownloadTask`](avaggregateassetdownloadtask.md) — A task that downloads multiple media selections for an asset. *(deprecated)*
