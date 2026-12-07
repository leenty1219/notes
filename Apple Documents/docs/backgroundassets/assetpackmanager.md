---
title: "AssetPackManager"
path: /documentation/backgroundassets/assetpackmanager
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanager
kind: class
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# AssetPackManager

*Class*

An actor that manages asset packs.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
actor AssetPackManager
```

## Mentioned in

- [Reducing download and storage demands with localized asset packs](reducing-download-and-storage-demands-with-localized-asset-packs.md)

## Overview

The first time that your code refers to the shared manager, Background Assets considers that your app is opting into automatic system management of your asset packs.

> **Important**
>
> When using the asset-pack manager, make sure that you also adopt the corresponding managed extension protocol, [`ManagedDownloaderExtension`](manageddownloaderextension.md) (for self-hosted asset packs) or `StoreDownloaderExtension` from StoreKit (for Apple-hosted asset packs). Not doing so is a programmer error.

## Topics

### Getting the shared manager

- [`shared`](assetpackmanager/shared.md) — The shared manager.

### Tracking downloads

- [`statusUpdates`](assetpackmanager/statusupdates.md) — An asynchronous sequence of download-status updates for all asset packs.
- [`statusUpdates(forAssetPackWithID:)`](assetpackmanager/statusupdates(forassetpackwithid_)~c0866c.md) — Returns an asynchronous sequence of download-status updates for the asset pack with the specified ID.
- [`AssetPackManager.DownloadStatusUpdate`](assetpackmanager/downloadstatusupdate.md) — Statuses of an asset-pack download.

### Accessing asset packs

- [`manifest`](assetpackmanager/manifest.md) — The manifest of asset packs that are available to download.
- [`AssetPackManifest`](assetpackmanifest.md) — A manifest of asset packs that are available to download.
- [`allAssetPacks`](assetpackmanager/allassetpacks.md) — The asset packs that are available to download. *(deprecated)*
- [`assetPack(withID:)`](assetpackmanager/assetpack(withid_)~323d77.md) — Returns the asset pack with the given ID. *(deprecated)*

### Accessing asset contents

- [`contents(at:searchingInAssetPackWithID:options:)`](assetpackmanager/contents(at_searchinginassetpackwithid_options_)~fb08e6.md) — Returns the contents of an asset file at the specified relative path.
- [`contents(at:asLocalizedFor:options:)`](assetpackmanager/contents(at_aslocalizedfor_options_)~566dd7.md) — Returns the contents of a localized asset file at the specified relative path.
- [`descriptor(for:searchingInAssetPackWithID:)`](assetpackmanager/descriptor(for_searchinginassetpackwithid_)~7881b7.md) — Opens and returns a file descriptor for an asset file at the specified relative path.
- [`descriptor(for:asLocalizedFor:)`](assetpackmanager/descriptor(for_aslocalizedfor_)~f2cbaf.md) — Opens and returns a file descriptor for a localized asset file at the specified relative path.
- [`url(for:)`](assetpackmanager/url(for_)~e19d47.md) — Returns a URL for the specified relative path.
- [`url(for:asLocalizedFor:)`](assetpackmanager/url(for_aslocalizedfor_)~761a9e.md) — Returns a URL for the specified relative path.

### Managing asset packs

- [`checkForUpdates()`](assetpackmanager/checkforupdates().md) — Gets the latest asset-pack information from the server, updates outdated asset packs, and removes obsolete asset packs.
- [`ensureLocalAvailability(of:requireLatestVersion:)`](assetpackmanager/ensurelocalavailability(of_requirelatestversion_)~02fb4c.md) — Ensures that an asset pack is available locally, performing a download if necessary.
- [`ensureLocalAvailability(of:requireLatestVersions:)`](assetpackmanager/ensurelocalavailability(of_requirelatestversions_)~bec390.md) — Ensures the specified asset packs are available locally, performing a batch download if necessary.
- [`assetPackIsAvailableLocally(withID:)`](assetpackmanager/assetpackisavailablelocally(withid_)~a39340.md) — Checks whether an asset pack is available locally.
- [`status(relativeTo:)`](assetpackmanager/status(relativeto_)~6e2582.md) — Checks the current status relative to a particular asset pack.
- [`localStatus(ofAssetPackWithID:)`](assetpackmanager/localstatus(ofassetpackwithid_)~b8049c.md) — Checks an asset pack’s local status.
- [`AssetPack.Status`](assetpack/status.md) — The status of an asset pack.
- [`remove(assetPackWithID:)`](assetpackmanager/remove(assetpackwithid_)~9f4449.md) — Removes the specified asset pack from the device.
- [`status(ofAssetPackWithID:)`](assetpackmanager/status(ofassetpackwithid_)~ae57e6.md) — Checks an asset pack’s status. *(deprecated)*
- [`ensureLocalAvailability(of:)`](assetpackmanager/ensurelocalavailability(of_)~d91744.md) — Ensures that the specified asset pack is available locally, performing a download if necessary. *(deprecated)*

### Inspecting language support

- [`locallyAvailableLanguages`](assetpackmanager/locallyavailablelanguages.md) — The languages used by asset packs that are localized and are available locally.
- [`resolvedLanguage`](assetpackmanager/resolvedlanguage.md) — The language that best matches current preferences and for which the system automatically makes localized asset packs available locally.
- [`reconcilePreferredLanguages()`](assetpackmanager/reconcilepreferredlanguages().md) — Reconciles the set of locally available asset packs with the current preferred languages.

### Handling errors

- [`AssetPackManager.LocalAvailabilityError`](assetpackmanager/localavailabilityerror.md) — An error that provides information about local asset pack availability, distinguishing between successes and failures.

### Instance Methods

- [`localSize(ofAssetPackWithID:calculationMethod:)`](assetpackmanager/localsize(ofassetpackwithid_calculationmethod_)~3fbf13.md) — Calculates a locally available asset pack’s installation size.
- [`localVersion(ofAssetPackWithID:)`](assetpackmanager/localversion(ofassetpackwithid_)~a6a9a5.md) — Returns a locally available asset pack’s version number.

## Relationships

### Conforms To

- [`Actor`](../swift/actor.md) — Common protocol to which all actors conform.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managed asset packs

- [`AssetPack`](assetpack.md) — An archive of assets that the system downloads together.
- [`AssetPackManifest`](assetpackmanifest.md) — A manifest of asset packs that are available to download.
- [`ManagedDownloaderExtension`](manageddownloaderextension.md) — An app extension that uses the system implementation to schedule asset-pack downloads automatically.
- [`BAAppGroupID`](../bundleresources/information-property-list/baappgroupid.md) — The app group identifier that you share between your app and the extension that uses asset packs.
- [`BAHasManagedAssetPacks`](../bundleresources/information-property-list/bahasmanagedassetpacks.md) — A Boolean value that indicates whether you let the system automatically manage your asset packs.
