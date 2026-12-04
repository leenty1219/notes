---
title: "AssetPackManifest"
path: /documentation/backgroundassets/assetpackmanifest
url: https://developer.apple.com/documentation/backgroundassets/assetpackmanifest
kind: struct
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# AssetPackManifest

*Structure*

A manifest of asset packs that are available to download.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
struct AssetPackManifest
```

## Mentioned in

- [Reducing download and storage demands with localized asset packs](reducing-download-and-storage-demands-with-localized-asset-packs.md)

## Topics

### Creating an asset pack manifest

- [`init(contentsOf:appGroupID:)`](assetpackmanifest/init(contentsof_appgroupid_)~fcab00.md) — Creates a manifest in memory given a URL to the manifest’s representation as a JSON file on disk.
- [`init(from:appGroupID:)`](assetpackmanifest/init(from_appgroupid_)~020109.md) — Creates a manifest in memory given JSON-encoded data.

### Accessing downloads

- [`allDownloads(for:)`](assetpackmanifest/alldownloads(for_)~9289ae.md) — Creates download objects for every applicable asset pack in this manifest, which can be scheduled with the download manager.

### Getting asset packs

- [`assetPacks`](assetpackmanifest/assetpacks.md) — The asset packs in this manifest that are available to download.
- [`assetPack(withID:)`](assetpackmanifest/assetpack(withid_)~323d77.md) — Returns the asset pack in this manifest with the given ID.

### Getting localized asset packs

- [`localizedAssetPacks`](assetpackmanifest/localizedassetpacks.md) — The subset of asset packs in this manifest that best match the current preferred languages.
- [`localizedAssetPacks(for:)`](assetpackmanifest/localizedassetpacks(for_)~724e9d.md) — Returns the subset of asset packs in this manifest that are available to download and that best match the specified language.

### Inspecting asset pack localization

- [`primaryLanguage`](assetpackmanifest/primarylanguage.md) — The app’s primary language as configured in App Store Connect.
- [`availableLanguages`](assetpackmanifest/availablelanguages.md) — The languages for which asset packs in this manifest are localized.
- [`resolvedLanguage`](assetpackmanifest/resolvedlanguage.md) — The language that best matches current preferences and for which a localized asset pack is available locally.

### Supporting types

- [`AssetPackManifest.DecodingConfiguration`](assetpackmanifest/decodingconfiguration.md) — A structure that includes information for decoding an asset-pack manifest.

## Relationships

### Conforms To

- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`DecodableWithConfiguration`](../foundation/decodablewithconfiguration.md) — A protocol for types that support decoding when supplied with an additional configuration type.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managed asset packs

- [`AssetPack`](assetpack.md) — An archive of assets that the system downloads together.
- [`AssetPackManager`](assetpackmanager.md) — An actor that manages asset packs.
- [`ManagedDownloaderExtension`](manageddownloaderextension.md) — An app extension that uses the system implementation to schedule asset-pack downloads automatically.
- [`BAAppGroupID`](../bundleresources/information-property-list/baappgroupid.md) — The app group identifier that you share between your app and the extension that uses asset packs.
- [`BAHasManagedAssetPacks`](../bundleresources/information-property-list/bahasmanagedassetpacks.md) — A Boolean value that indicates whether you let the system automatically manage your asset packs.
