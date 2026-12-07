---
title: "AVURLAssetAllowsCellularAccessKey"
path: /documentation/avfoundation/avurlassetallowscellularaccesskey
url: https://developer.apple.com/documentation/avfoundation/avurlassetallowscellularaccesskey
kind: var
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# AVURLAssetAllowsCellularAccessKey

*Global Variable*

A Boolean value that indicates whether the system can make network requests on behalf of the asset when connected to a cellular network.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
let AVURLAssetAllowsCellularAccessKey: String
```

## Discussion

The default behavior of [`AVURLAsset`](avurlasset.md) allows requests over cellular networks. Set this value to [`false`](../swift/false.md) at initialization time to restrict the default behavior.

## See Also

### Options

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
