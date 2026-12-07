---
title: "AVAssetResourceLoadingRequestStreamingContentKeyRequestRequiresPersistentKey"
path: /documentation/avfoundation/avassetresourceloadingrequeststreamingcontentkeyrequestrequirespersistentkey
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloadingrequeststreamingcontentkeyrequestrequirespersistentkey
kind: var
module: AVFoundation
platforms: "iOS 9.0+ (deprecated 18.0), iPadOS 9.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.14+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0)"
---

# AVAssetResourceLoadingRequestStreamingContentKeyRequestRequiresPersistentKey

*Global Variable*

Specifies whether the content key request requires a persistable key to be returned from the key vendor.

**Availability:** iOS 9.0+ (deprecated 18.0), iPadOS 9.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.14+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0)

```swift
let AVAssetResourceLoadingRequestStreamingContentKeyRequestRequiresPersistentKey: String
```

## See Also

### Accessing the request data

- [`request`](avassetresourceloadingrequest/request.md) — The URL request object for the resource.
- [`requestor`](avassetresourceloadingrequest/requestor.md) — The asset resource requestor that made the request.
- [`contentInformationRequest`](avassetresourceloadingrequest/contentinformationrequest.md) — The information for a requested resource.
- [`dataRequest`](avassetresourceloadingrequest/datarequest.md) — The range of requested resource data.
- [`redirect`](avassetresourceloadingrequest/redirect.md) — An URL request instance if the loading request was redirected.
- [`streamingContentKeyRequestData(forApp:contentIdentifier:options:)`](avassetresourceloadingrequest/streamingcontentkeyrequestdata(forapp_contentidentifier_options_)~ae5154.md) — Obtains key request data for a specific combination of application and content. *(deprecated)*
- [`persistentContentKey(fromKeyVendorResponse:options:)`](avassetresourceloadingrequest/persistentcontentkey(fromkeyvendorresponse_options_)~906ad0.md) — Obtains a persistable content key from a context. *(deprecated)*
