---
title: "AssetPack"
path: /documentation/backgroundassets/assetpack
url: https://developer.apple.com/documentation/backgroundassets/assetpack
kind: struct
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# AssetPack

*Structure*

An archive of assets that the system downloads together.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
struct AssetPack
```

## Mentioned in

- [Downloading Apple-hosted asset packs](downloading-apple-hosted-asset-packs.md)

## Overview

An instance of this structure can be invalidated when the asset pack that it represents is updated on the server.

## Topics

### Identifying assets

- [`id`](assetpack/id.md) — A unique ID for the asset pack.
- [`version`](assetpack/version.md) — The asset pack’s version number.

### Accessing asset details

- [`AssetPack.Status`](assetpack/status.md) — The status of an asset pack.
- [`userInfo`](assetpack/userinfo.md) — JSON-encoded custom information that’s associated with the asset pack.

### Accessing asset language

- [`language`](assetpack/language.md) — The language for which this asset pack is localized.
- [`Locale.Language`](../foundation/locale/language-swift.struct.md) — A type that represents a language, as used in a locale.

### Downloading assets

- [`download(for:)`](assetpack/download(for_)~b33931.md) — Creates a download object for the asset pack that you schedule using a download manager.
- [`downloadSize`](assetpack/downloadsize.md) — The size of the download file containing the asset pack in bytes.

## Relationships

### Conforms To

- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`DecodableWithConfiguration`](../foundation/decodablewithconfiguration.md) — A protocol for types that support decoding when supplied with an additional configuration type.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Identifiable`](../swift/identifiable.md) — A class of types whose instances hold the value of an entity with stable identity.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managed asset packs

- [`AssetPackManager`](assetpackmanager.md) — An actor that manages asset packs.
- [`AssetPackManifest`](assetpackmanifest.md) — A manifest of asset packs that are available to download.
- [`ManagedDownloaderExtension`](manageddownloaderextension.md) — An app extension that uses the system implementation to schedule asset-pack downloads automatically.
- [`BAAppGroupID`](../bundleresources/information-property-list/baappgroupid.md) — The app group identifier that you share between your app and the extension that uses asset packs.
- [`BAHasManagedAssetPacks`](../bundleresources/information-property-list/bahasmanagedassetpacks.md) — A Boolean value that indicates whether you let the system automatically manage your asset packs.
