---
title: "ManagedDownloaderExtension"
path: /documentation/backgroundassets/manageddownloaderextension
url: https://developer.apple.com/documentation/backgroundassets/manageddownloaderextension
kind: protocol
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# ManagedDownloaderExtension

*Protocol*

An app extension that uses the system implementation to schedule asset-pack downloads automatically.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
protocol ManagedDownloaderExtension : BADownloaderExtension where Self.Configuration : ManagedDownloaderExtensionConfiguration
```

## Overview

The protocol provides default implementations for all of the inherited `BADownloaderExtension` requirements.

> **Warning**
>
> Don’t implement any of the inherited `BADownloaderExtension` requirements aside from, optionally, [`backgroundDownload(_:didReceive:)`](badownloaderextension-qwaw/backgrounddownload(__didreceive_)~0f1bf0.md).

## Topics

### Downloading assets

- [`shouldDownload(_:)`](manageddownloaderextension/shoulddownload(__)~ba5afd.md) — Determines whether to download an asset pack.

## Relationships

### Inherits From

- [`AppExtension`](../extensionfoundation/appextension.md) — An interface you use to declare the content, structure, and behavior of an app extension.
- [`BADownloaderExtension`](badownloaderextension-qwaw.md) — An interface for reacting to app life-cycle events and processing concluded asset downloads while your app isn’t running.

## See Also

### Managed asset packs

- [`AssetPack`](assetpack.md) — An archive of assets that the system downloads together.
- [`AssetPackManager`](assetpackmanager.md) — An actor that manages asset packs.
- [`AssetPackManifest`](assetpackmanifest.md) — A manifest of asset packs that are available to download.
- [`BAAppGroupID`](../bundleresources/information-property-list/baappgroupid.md) — The app group identifier that you share between your app and the extension that uses asset packs.
- [`BAHasManagedAssetPacks`](../bundleresources/information-property-list/bahasmanagedassetpacks.md) — A Boolean value that indicates whether you let the system automatically manage your asset packs.
