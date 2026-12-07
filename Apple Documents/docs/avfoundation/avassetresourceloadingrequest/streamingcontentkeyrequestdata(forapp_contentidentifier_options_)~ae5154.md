---
title: "streamingContentKeyRequestData(forApp:contentIdentifier:options:)"
path: /documentation/avfoundation/avassetresourceloadingrequest/streamingcontentkeyrequestdata(forapp:contentidentifier:options:)
url: https://developer.apple.com/documentation/avfoundation/avassetresourceloadingrequest/streamingcontentkeyrequestdata(forapp:contentidentifier:options:)
kind: method
module: AVFoundation
platforms: "iOS 7.0+ (deprecated 18.0), iPadOS 7.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.9+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0)"
---

# streamingContentKeyRequestData(forApp:contentIdentifier:options:)

*Instance Method*

Obtains key request data for a specific combination of application and content.

**Availability:** iOS 7.0+ (deprecated 18.0), iPadOS 7.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.9+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0)

```swift
func streamingContentKeyRequestData(forApp appIdentifier: Data, contentIdentifier: Data, options: [String : Any]? = nil) throws -> Data
```

## Parameters

- `appIdentifier`: An opaque content identifier for the application. The value of this identifier depends on the particular system used to provide the decryption key.
- `contentIdentifier`: An opaque identifier for the content. The value of this identifier depends on the particular system used to provide the decryption key.
- `options`: Additional information necessary to obtain the key, or `nil` if no additional information is required.

## Return Value

The key request data that must be transmitted to the key vendor to obtain the content key.

## Topics

### Configuration options

- [`AVAssetResourceLoadingRequestStreamingContentKeyRequestRequiresPersistentKey`](../avassetresourceloadingrequeststreamingcontentkeyrequestrequirespersistentkey.md) — Specifies whether the content key request requires a persistable key to be returned from the key vendor. *(deprecated)*

## See Also

### Accessing the request data

- [`request`](request.md) — The URL request object for the resource.
- [`requestor`](requestor.md) — The asset resource requestor that made the request.
- [`contentInformationRequest`](contentinformationrequest.md) — The information for a requested resource.
- [`dataRequest`](datarequest.md) — The range of requested resource data.
- [`redirect`](redirect.md) — An URL request instance if the loading request was redirected.
- [`persistentContentKey(fromKeyVendorResponse:options:)`](persistentcontentkey(fromkeyvendorresponse_options_)~906ad0.md) — Obtains a persistable content key from a context. *(deprecated)*
- [`AVAssetResourceLoadingRequestStreamingContentKeyRequestRequiresPersistentKey`](../avassetresourceloadingrequeststreamingcontentkeyrequestrequirespersistentkey.md) — Specifies whether the content key request requires a persistable key to be returned from the key vendor. *(deprecated)*
