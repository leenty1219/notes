---
title: "Fetching Assets"
path: /documentation/photokit/fetching-assets
url: https://developer.apple.com/documentation/photokit/fetching-assets
kind: article
module: Photos
---

# Fetching Assets

*Article*

Retrieve asset metadata or request full asset content.

## Overview

You fetch assets to begin working with them. Use the class methods listed in Fetching Assets to retrieve one or more [`PHAsset`](../photos/phasset.md) instances representing the assets you want to display or edit. For example, to fetch all the assets in an asset collection (such as an album or moment), use the [`fetchAssets(in:options:)`](../photos/phasset/fetchassets(in_options_)~6ede46.md) method. Each fetch method takes a [`PHFetchOptions`](../photos/phfetchoptions.md) parameter that you use to specify the assets to retrieve and how to sort them.

> **Important**
>
>  Accessing or modifying the Photos library requires explicit authorization from the user. The first time you call one of the methods listed in Fetching Assets, Photos automatically prompts the user for authorization. Alternatively, you can use the [`PHPhotoLibrary`](../photos/phphotolibrary.md) [`requestAuthorization(_:)`](../photos/phphotolibrary/requestauthorization(__)~207607.md) method to prompt the user at a time of your choosing. For more information, see `Requesting Authorization to Access Photos`.

## See Also

### Fetching Assets

- [`fetchAssets(in:options:)`](../photos/phasset/fetchassets(in_options_)~6ede46.md) — Retrieves assets from the specified asset collection.
- [`fetchAssets(with:options:)`](../photos/phasset/fetchassets(with_options_)~684e14.md) — Retrieves assets with the specified media type.
- [`fetchAssets(withLocalIdentifiers:options:)`](../photos/phasset/fetchassets(withlocalidentifiers_options_)~d0cbe0.md) — Retrieves assets with the specified local-device-specific unique identifiers.
- [`fetchKeyAssets(in:options:)`](../photos/phasset/fetchkeyassets(in_options_)~6d7708.md) — Retrieves assets marked as key assets in the specified asset collection.
- [`fetchAssets(with:)`](../photos/phasset/fetchassets(with_)~763b84.md) — Retrieves all assets matching the specified options.
- [`fetchAssets(withBurstIdentifier:options:)`](../photos/phasset/fetchassets(withburstidentifier_options_)~89ea07.md) — Retrieves assets with the specified burst photo sequence identifier.
- [`fetchAssets(withALAssetURLs:options:)`](../photos/phasset/fetchassets(withalasseturls_options_)~48b82a.md) — Retrieves assets using URLs provided by the Assets Library framework. *(deprecated)*
