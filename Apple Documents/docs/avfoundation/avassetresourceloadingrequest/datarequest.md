---
title: "dataRequest"
path: /documentation/avfoundation/avassetresourceloadingrequest/datarequest
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloadingrequest/datarequest
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# dataRequest

*Instance Property*

The range of requested resource data.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var dataRequest: AVAssetResourceLoadingDataRequest? { get }
```

## Discussion

An instance of [`AVAssetResourceLoadingDataRequest`](../avassetresourceloadingdatarequest.md) that indicates the range of resource data that’s being requested. The value of this property is `nil` if no data is being requested.

If the loading request’s [`contentInformationRequest`](contentinformationrequest.md) isn’t `nil`, set that request’s properties before you respond to any data request.

## See Also

### Accessing the request data

- [`request`](request.md) — The URL request object for the resource.
- [`requestor`](requestor.md) — The asset resource requestor that made the request.
- [`contentInformationRequest`](contentinformationrequest.md) — The information for a requested resource.
- [`redirect`](redirect.md) — An URL request instance if the loading request was redirected.
- [`streamingContentKeyRequestData(forApp:contentIdentifier:options:)`](streamingcontentkeyrequestdata(forapp_contentidentifier_options_)~ae5154.md) — Obtains key request data for a specific combination of application and content. *(deprecated)*
- [`persistentContentKey(fromKeyVendorResponse:options:)`](persistentcontentkey(fromkeyvendorresponse_options_)~906ad0.md) — Obtains a persistable content key from a context. *(deprecated)*
- [`AVAssetResourceLoadingRequestStreamingContentKeyRequestRequiresPersistentKey`](../avassetresourceloadingrequeststreamingcontentkeyrequestrequirespersistentkey.md) — Specifies whether the content key request requires a persistable key to be returned from the key vendor. *(deprecated)*
