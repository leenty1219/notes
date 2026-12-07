---
title: "init(clearKeyData:initializationVector:)"
path: /documentation/avfoundation/avcontentkeyresponse/init(clearkeydata:initializationvector:)
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyresponse/init(clearkeydata:initializationvector:)
kind: init
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 7.0+"
---

# init(clearKeyData:initializationVector:)

*Initializer*

Creates a new key response object for key data and initialization vector sent in the clear.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 7.0+

```swift
convenience init(clearKeyData keyData: Data, initializationVector: Data?)
```

## Parameters

- `keyData`: The key used for decrypting content.
- `initializationVector`: The initialization vector used for decrypting content. This value is `nil` when the initialization vector is contained in the media to be decrypted.

## Return Value

Returns a new [`AVContentKeyResponse`](../avcontentkeyresponse.md) object to decrypt content.

## Discussion

Use the results of this initializer when the content key session creates a key request using the [`clearKey`](../avcontentkeysystem/clearkey.md) parameter. The results are then passed to the [`processContentKeyResponse(_:)`](../avcontentkeyrequest/processcontentkeyresponse(__)~dfb4b5.md) method to supply the decrypter with key data.

## See Also

### Creating new content key responses

- [`init(fairPlayStreamingKeyResponseData:)`](init(fairplaystreamingkeyresponsedata_)~6830a9.md) — Creates a content key response with an encrypted key response data blob when FairPlay Streaming is the key delivery method.
- [`init(authorizationTokenData:)`](init(authorizationtokendata_)~34d438.md) — Creates a content key response with an authorization token.
