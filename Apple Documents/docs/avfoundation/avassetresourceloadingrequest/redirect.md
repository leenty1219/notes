---
title: "redirect"
path: /documentation/avfoundation/avassetresourceloadingrequest/redirect
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloadingrequest/redirect
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# redirect

*Instance Property*

An URL request instance if the loading request was redirected.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var redirect: URLRequest? { get set }
```

## Discussion

Set this property to an instance of [`NSURLRequest`](../../foundation/nsurlrequest.md) indicating a redirection of the loading request to another URL.

If no redirection is needed, the value of this property must be `nil`, which is the default.

## See Also

### Accessing the request data

- [`request`](request.md) — The URL request object for the resource.
- [`requestor`](requestor.md) — The asset resource requestor that made the request.
- [`contentInformationRequest`](contentinformationrequest.md) — The information for a requested resource.
- [`dataRequest`](datarequest.md) — The range of requested resource data.
- [`streamingContentKeyRequestData(forApp:contentIdentifier:options:)`](streamingcontentkeyrequestdata(forapp_contentidentifier_options_)~ae5154.md) — Obtains key request data for a specific combination of application and content. *(deprecated)*
- [`persistentContentKey(fromKeyVendorResponse:options:)`](persistentcontentkey(fromkeyvendorresponse_options_)~906ad0.md) — Obtains a persistable content key from a context. *(deprecated)*
- [`AVAssetResourceLoadingRequestStreamingContentKeyRequestRequiresPersistentKey`](../avassetresourceloadingrequeststreamingcontentkeyrequestrequirespersistentkey.md) — Specifies whether the content key request requires a persistable key to be returned from the key vendor. *(deprecated)*
