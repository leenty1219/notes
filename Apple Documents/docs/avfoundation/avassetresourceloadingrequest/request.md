---
title: "request"
path: /documentation/avfoundation/avassetresourceloadingrequest/request
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloadingrequest/request
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# request

*Instance Property*

The URL request object for the resource.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var request: URLRequest { get }
```

## Discussion

Use the value in this property to identify the requested resource and to formulate an appropriate response object.

## See Also

### Accessing the request data

- [`requestor`](requestor.md) — The asset resource requestor that made the request.
- [`contentInformationRequest`](contentinformationrequest.md) — The information for a requested resource.
- [`dataRequest`](datarequest.md) — The range of requested resource data.
- [`redirect`](redirect.md) — An URL request instance if the loading request was redirected.
- [`streamingContentKeyRequestData(forApp:contentIdentifier:options:)`](streamingcontentkeyrequestdata(forapp_contentidentifier_options_)~ae5154.md) — Obtains key request data for a specific combination of application and content. *(deprecated)*
- [`persistentContentKey(fromKeyVendorResponse:options:)`](persistentcontentkey(fromkeyvendorresponse_options_)~906ad0.md) — Obtains a persistable content key from a context. *(deprecated)*
- [`AVAssetResourceLoadingRequestStreamingContentKeyRequestRequiresPersistentKey`](../avassetresourceloadingrequeststreamingcontentkeyrequestrequirespersistentkey.md) — Specifies whether the content key request requires a persistable key to be returned from the key vendor. *(deprecated)*
