---
title: "requestor"
path: /documentation/avfoundation/avassetresourceloadingrequest/requestor
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloadingrequest/requestor
kind: property
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+"
---

# requestor

*Instance Property*

The asset resource requestor that made the request.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+

```swift
var requestor: AVAssetResourceLoadingRequestor { get }
```

## See Also

### Accessing the request data

- [`request`](request.md) — The URL request object for the resource.
- [`contentInformationRequest`](contentinformationrequest.md) — The information for a requested resource.
- [`dataRequest`](datarequest.md) — The range of requested resource data.
- [`redirect`](redirect.md) — An URL request instance if the loading request was redirected.
- [`streamingContentKeyRequestData(forApp:contentIdentifier:options:)`](streamingcontentkeyrequestdata(forapp_contentidentifier_options_)~ae5154.md) — Obtains key request data for a specific combination of application and content. *(deprecated)*
- [`persistentContentKey(fromKeyVendorResponse:options:)`](persistentcontentkey(fromkeyvendorresponse_options_)~906ad0.md) — Obtains a persistable content key from a context. *(deprecated)*
- [`AVAssetResourceLoadingRequestStreamingContentKeyRequestRequiresPersistentKey`](../avassetresourceloadingrequeststreamingcontentkeyrequestrequirespersistentkey.md) — Specifies whether the content key request requires a persistable key to be returned from the key vendor. *(deprecated)*
