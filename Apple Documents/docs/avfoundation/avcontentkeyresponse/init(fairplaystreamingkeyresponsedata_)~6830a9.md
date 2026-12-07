---
title: "init(fairPlayStreamingKeyResponseData:)"
path: /documentation/avfoundation/avcontentkeyresponse/init(fairplaystreamingkeyresponsedata:)
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyresponse/init(fairplaystreamingkeyresponsedata:)
kind: init
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# init(fairPlayStreamingKeyResponseData:)

*Initializer*

Creates a content key response with an encrypted key response data blob when FairPlay Streaming is the key delivery method.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
convenience init(fairPlayStreamingKeyResponseData keyResponseData: Data)
```

## Parameters

- `keyResponseData`: The key data from the FairPlay Streaming key server.

## Return Value

Returns a new [`AVContentKeyResponse`](../avcontentkeyresponse.md) object to decrypt content.

## Discussion

Use the results of this initializer when the content key session creates a key request using the [`fairPlayStreaming`](../avcontentkeysystem/fairplaystreaming.md) parameter. The results are then passed to the [`processContentKeyResponse(_:)`](../avcontentkeyrequest/processcontentkeyresponse(__)~dfb4b5.md) method to supply the decrypter with key data.

## See Also

### Creating new content key responses

- [`init(clearKeyData:initializationVector:)`](init(clearkeydata_initializationvector_)~eb8e34.md) — Creates a new key response object for key data and initialization vector sent in the clear.
- [`init(authorizationTokenData:)`](init(authorizationtokendata_)~34d438.md) — Creates a content key response with an authorization token.
