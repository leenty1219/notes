---
title: "contentInformationRequest"
path: /documentation/avfoundation/avassetresourceloadingrequest/contentinformationrequest
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloadingrequest/contentinformationrequest
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# contentInformationRequest

*Instance Property*

The information for a requested resource.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var contentInformationRequest: AVAssetResourceLoadingContentInformationRequest? { get }
```

## Discussion

An instance of [`AVAssetResourceLoadingContentInformationRequest`](../avassetresourceloadingcontentinformationrequest.md) that you populate with information about the resource. The value of this property is `nil` if no such information is being requested.

## See Also

### Accessing the request data

- [`request`](request.md) — The URL request object for the resource.
- [`requestor`](requestor.md) — The asset resource requestor that made the request.
- [`dataRequest`](datarequest.md) — The range of requested resource data.
- [`redirect`](redirect.md) — An URL request instance if the loading request was redirected.
- [`streamingContentKeyRequestData(forApp:contentIdentifier:options:)`](streamingcontentkeyrequestdata(forapp_contentidentifier_options_)~ae5154.md) — Obtains key request data for a specific combination of application and content. *(deprecated)*
- [`persistentContentKey(fromKeyVendorResponse:options:)`](persistentcontentkey(fromkeyvendorresponse_options_)~906ad0.md) — Obtains a persistable content key from a context. *(deprecated)*
- [`AVAssetResourceLoadingRequestStreamingContentKeyRequestRequiresPersistentKey`](../avassetresourceloadingrequeststreamingcontentkeyrequestrequirespersistentkey.md) — Specifies whether the content key request requires a persistable key to be returned from the key vendor. *(deprecated)*
