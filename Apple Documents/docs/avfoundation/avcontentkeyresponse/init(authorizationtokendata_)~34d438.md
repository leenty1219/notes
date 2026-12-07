---
title: "init(authorizationTokenData:)"
path: /documentation/avfoundation/avcontentkeyresponse/init(authorizationtokendata:)
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyresponse/init(authorizationtokendata:)
kind: init
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# init(authorizationTokenData:)

*Initializer*

Creates a content key response with an authorization token.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
convenience init(authorizationTokenData: Data)
```

## Parameters

- `authorizationTokenData`: A data value that contains the authorization token.

## See Also

### Creating new content key responses

- [`init(clearKeyData:initializationVector:)`](init(clearkeydata_initializationvector_)~eb8e34.md) — Creates a new key response object for key data and initialization vector sent in the clear.
- [`init(fairPlayStreamingKeyResponseData:)`](init(fairplaystreamingkeyresponsedata_)~6830a9.md) — Creates a content key response with an encrypted key response data blob when FairPlay Streaming is the key delivery method.
