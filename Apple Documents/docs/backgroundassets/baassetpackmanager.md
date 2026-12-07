---
title: "BAAssetPackManager"
path: /documentation/backgroundassets/baassetpackmanager
url: https://developer.apple.com/documentation/backgroundassets/baassetpackmanager
kind: class
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# BAAssetPackManager

*Class*

A class that manages asset packs.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```occ
@interface BAAssetPackManager : NSObject
```

## Mentioned in

- [Reducing download and storage demands with localized asset packs](reducing-download-and-storage-demands-with-localized-asset-packs.md)

## Overview

The first time that your code refers to the shared manager, Background Assets considers that your application is opting into automatic system management of your asset packs.

> **Important**
>
> When using the asset-pack manager, make sure that you also adopt the corresponding managed extension protocol. For applications that use Apple hosting, the corresponding protocol is `SKDownloaderExtension` from StoreKit. For other applications, the corresponding protocol is [`BAManagedDownloaderExtension`](bamanageddownloaderextension.md). Not adopting the right protocol is a programmer error.

## Topics

### Getting the shared manager

- [`sharedManager`](baassetpackmanager/sharedmanager.md) — The shared asset-pack manager.

### Tracking downloads

- [`delegate`](baassetpackmanager/delegate.md) — An object that receives notifications about events that occur as an asset pack is downloaded.
- [`BAManagedAssetPackDownloadDelegate`](bamanagedassetpackdownloaddelegate.md) — An object that handles status updates when downloading an asset pack.

### Accessing asset packs

- [`getManifestWithCompletionHandler:`](baassetpackmanager/getmanifestwithcompletionhandler_~c02b09.md) — Gets the manifest of asset packs that are available to download.
- [`BAAssetPackManifest`](baassetpackmanifest.md) — A manifest of asset packs that are available to download.
- [`getAllAssetPacksWithCompletionHandler:`](baassetpackmanager/getallassetpackswithcompletionhandler_~86483c.md) — Gets the asset packs that are available to download. *(deprecated)*
- [`getAssetPackWithIdentifier:completionHandler:`](baassetpackmanager/getassetpackwithidentifier_completionhandler_~d8d29a.md) — Gets the asset pack with the given identifier. *(deprecated)*

### Accessing asset contents

- [`contentsAtPath:searchingInAssetPackWithIdentifier:options:error:`](baassetpackmanager/contentsatpath_searchinginassetpackwithidentifier_options_error_~76596b.md) — Returns the contents of an asset file at the specified relative path.
- [`contentsAtPath:asLocalizedForLanguage:options:error:`](baassetpackmanager/contentsatpath_aslocalizedforlanguage_options_error_~9344f7.md) — Returns the contents of a localized asset file at the specified relative path.
- [`fileDescriptorForPath:searchingInAssetPackWithIdentifier:error:`](baassetpackmanager/filedescriptorforpath_searchinginassetpackwithidentifier_error_~429c3c.md) — Opens and returns a file descriptor for the asset file at the specified relative path.
- [`fileDescriptorForPath:asLocalizedForLanguage:error:`](baassetpackmanager/filedescriptorforpath_aslocalizedforlanguage_error_~594a41.md) — Opens and returns a file descriptor for a localized asset file at the specified relative path.
- [`URLForPath:error:`](baassetpackmanager/urlforpath_error_~c5c801.md) — Returns a URL for the specified relative path.
- [`URLForPath:asLocalizedForLanguage:error:`](baassetpackmanager/urlforpath_aslocalizedforlanguage_error_~83bf59.md) — Returns a URL for the specified relative path.

### Managing asset packs

- [`checkForUpdatesWithCompletionHandler:`](baassetpackmanager/checkforupdateswithcompletionhandler_~669fd6.md) — Gets the latest asset-pack information from the server, updates outdated asset packs, and removes obsolete asset packs.
- [`ensureLocalAvailabilityOfAssetPack:completionHandler:`](baassetpackmanager/ensurelocalavailabilityofassetpack_completionhandler_~098cdf.md) — Ensures that the specified asset pack is available locally, performing a download if necessary.
- [`ensureLocalAvailabilityOfAssetPacks:completionHandler:`](baassetpackmanager/ensurelocalavailabilityofassetpacks_completionhandler_~d2c27c.md) — Ensures that the specified asset packs are available locally.
- [`ensureLocalAvailabilityOfAssetPack:requireLatestVersion:completionHandler:`](baassetpackmanager/ensurelocalavailabilityofassetpack_requirelatestversion_completionhandler_~3ed45a.md) — Ensures that the specified asset pack is available locally, performing a download if necessary.
- [`ensureLocalAvailabilityOfAssetPacks:requireLatestVersions:completionHandler:`](baassetpackmanager/ensurelocalavailabilityofassetpacks_requirelatestversions_completionhandler_~2108d2.md) — Ensures that the specified asset packs are available locally, performing a batch download if necessary.
- [`assetPackIsAvailableLocallyWithIdentifier:`](baassetpackmanager/assetpackisavailablelocallywithidentifier_~eec42d.md) — Checks whether the asset pack with the specified identifier is available locally.
- [`getStatusRelativeToAssetPack:completionHandler:`](baassetpackmanager/getstatusrelativetoassetpack_completionhandler_~b031b8.md) — Gets the current status relative to a particular asset pack.
- [`getLocalStatusOfAssetPackWithIdentifier:completionHandler:`](baassetpackmanager/getlocalstatusofassetpackwithidentifier_completionhandler_~ec394d.md) — Gets an asset pack’s local status.
- [`removeAssetPackWithIdentifier:completionHandler:`](baassetpackmanager/removeassetpackwithidentifier_completionhandler_~194049.md) — Removes the specified asset pack from the device.
- [`getStatusOfAssetPackWithIdentifier:completionHandler:`](baassetpackmanager/getstatusofassetpackwithidentifier_completionhandler_~f9a778.md) — Gets an asset pack’s status. *(deprecated)*

### Inspecting language support

- [`getLocallyAvailableLanguagesWithCompletionHandler:`](baassetpackmanager/getlocallyavailablelanguageswithcompletionhandler_~e4e73d.md) — Gets the languages used by asset packs that are localized and are available locally.
- [`resolvedLanguage`](baassetpackmanager/resolvedlanguage.md) — The language asset packs that are localized for which the system automatically makes available locally, represented as a BCP-47 identifier.
- [`reconcilePreferredLanguagesWithCompletionHandler:`](baassetpackmanager/reconcilepreferredlanguageswithcompletionhandler_~0692e8.md) — Reconciles the set of locally available asset packs with the current preferred languages.

### Instance Methods

- [`getLocalSizeOfAssetPackWithIdentifier:calculationMethod:completionHandler:`](baassetpackmanager/getlocalsizeofassetpackwithidentifier_calculationmethod_completionhandler_~d6d0fe.md) — Calculates a locally available asset pack’s installation size.
- [`localVersionOfAssetPackWithIdentifier:error:`](baassetpackmanager/localversionofassetpackwithidentifier_error_~f07b0e.md) — Returns a locally available asset pack’s version number.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

## See Also

### Managed asset packs

- [`BAAssetPack`](baassetpack.md) — An archive of assets that the system downloads together.
- [`BAAssetPackStatus`](baassetpackstatus.md) — The status of an asset pack.
- [`BAAssetPackManifest`](baassetpackmanifest.md) — A manifest of asset packs that are available to download.
- [`BAManagedDownloaderExtension`](bamanageddownloaderextension.md) — An application extension that uses the system implementation to schedule asset-pack downloads automatically.
- [`BAManagedAssetPackDownloadDelegate`](bamanagedassetpackdownloaddelegate.md) — An object that handles status updates when downloading an asset pack.
- [`BAAppGroupID`](../bundleresources/information-property-list/baappgroupid.md) — The app group identifier that you share between your app and the extension that uses asset packs.
- [`BAHasManagedAssetPacks`](../bundleresources/information-property-list/bahasmanagedassetpacks.md) — A Boolean value that indicates whether you let the system automatically manage your asset packs.
