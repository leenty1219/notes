---
title: "persistentContentKey(fromKeyVendorResponse:options:)"
path: /documentation/avfoundation/avassetresourceloadingrequest/persistentcontentkey(fromkeyvendorresponse:options:)
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloadingrequest/persistentcontentkey(fromkeyvendorresponse:options:)
kind: method
module: AVFoundation
platforms: "iOS 9.0+ (deprecated 18.0), iPadOS 9.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.15+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0)"
---

# persistentContentKey(fromKeyVendorResponse:options:)

*Instance Method*

Obtains a persistable content key from a context.

**Availability:** iOS 9.0+ (deprecated 18.0), iPadOS 9.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.15+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0)

```swift
func persistentContentKey(fromKeyVendorResponse keyVendorResponse: Data, options: [String : Any]? = nil) throws -> Data
```

## Parameters

- `keyVendorResponse`: The response returned from the key vendor as a result of a request generated from [`streamingContentKeyRequestData(forApp:contentIdentifier:options:)`](streamingcontentkeyrequestdata(forapp_contentidentifier_options_)~ae5154.md).
- `options`: Additional information necessary to obtain the key, or `nil` if no additional information is required.

## Return Value

The persistable content key.

## Discussion

The data returned from this method may be used to immediately satisfy an [`AVAssetResourceLoadingDataRequest`](../avassetresourceloadingdatarequest.md), as well as any subsequent requests for the same key URL. The value of [`contentType`](../avassetresourceloadingcontentinformationrequest/contenttype.md) must be set to [`AVStreamingKeyDeliveryPersistentContentKeyType`](../avstreamingkeydeliverypersistentcontentkeytype.md) when responding with data created with this method.

## See Also

### Accessing the request data

- [`request`](request.md) — The URL request object for the resource.
- [`requestor`](requestor.md) — The asset resource requestor that made the request.
- [`contentInformationRequest`](contentinformationrequest.md) — The information for a requested resource.
- [`dataRequest`](datarequest.md) — The range of requested resource data.
- [`redirect`](redirect.md) — An URL request instance if the loading request was redirected.
- [`streamingContentKeyRequestData(forApp:contentIdentifier:options:)`](streamingcontentkeyrequestdata(forapp_contentidentifier_options_)~ae5154.md) — Obtains key request data for a specific combination of application and content. *(deprecated)*
- [`AVAssetResourceLoadingRequestStreamingContentKeyRequestRequiresPersistentKey`](../avassetresourceloadingrequeststreamingcontentkeyrequestrequirespersistentkey.md) — Specifies whether the content key request requires a persistable key to be returned from the key vendor. *(deprecated)*
