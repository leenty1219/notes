---
title: "Initialization options"
path: /documentation/avfoundation/avurlasset-initialization-options
url: https://developer.apple.com/documentation/avfoundation/avurlasset-initialization-options
kind: collectionGroup
module: AVFoundation
---

# Initialization options

*API Collection*

Specify options to configure the initialization of a media asset.

## Topics

### Options

- [`AVURLAssetAllowsCellularAccessKey`](avurlassetallowscellularaccesskey.md) — A Boolean value that indicates whether the system can make network requests on behalf of the asset when connected to a cellular network.
- [`AVURLAssetAllowsConstrainedNetworkAccessKey`](avurlassetallowsconstrainednetworkaccesskey.md) — A Boolean value that indicates whether the system allows network requests on behalf of this asset to use the constrained interface.
- [`AVURLAssetAllowsExpensiveNetworkAccessKey`](avurlassetallowsexpensivenetworkaccesskey.md) — A Boolean value that indicates whether the system allows network requests on behalf of this asset to use the expensive interface.
- [`AVURLAssetHTTPCookiesKey`](avurlassethttpcookieskey.md) — The HTTP cookies that a URL asset may send with HTTP requests.
- [`AVURLAssetHTTPUserAgentKey`](avurlassethttpuseragentkey.md) — A key that specifies the user agent of requests that an asset makes.
- [`AVURLAssetOverrideMIMETypeKey`](avurlassetoverridemimetypekey.md) — A key that specifies the MIME type to use to identify the format of a media resource.
- [`AVURLAssetPreferPreciseDurationAndTimingKey`](avurlassetpreferprecisedurationandtimingkey.md) — A Boolean value that indicates whether the asset should provide accurate duration and precise random access by time.
- [`AVURLAssetPrimarySessionIdentifierKey`](avurlassetprimarysessionidentifierkey.md) — Specifies a UUID to set as the session identifier for HTTP requests that the asset makes.
- [`AVURLAssetReferenceRestrictionsKey`](avurlassetreferencerestrictionskey.md) — A value that represents the restrictions used by the asset when resolving references to external media data.
- [`AVURLAssetShouldSupportAliasDataReferencesKey`](avurlassetshouldsupportaliasdatareferenceskey.md) — A Boolean value that indicates whether the system parses and resolves alias data references in the asset.
- [`AVURLAssetURLRequestAttributionKey`](avurlasseturlrequestattributionkey.md) — A value that specifies the attribution of the URLs that this asset requests.
- [`AVURLAssetShouldParseExternalSphericalTagsKey`](avurlassetshouldparseexternalsphericaltagskey.md) — Indicates whether additional projected media signaling in the asset should be parsed and resolved as format description extensions.

## See Also

### Creating an asset

- [`init(url:)`](avurlasset/init(url_)~0e5440.md) — Creates an asset that models the media at the specified URL.
- [`init(url:options:)`](avurlasset/init(url_options_)-2x8uu~30ab5a.md) — Creates an asset that models the media resource at the specified URL.
