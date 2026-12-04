---
title: "backgroundDownload(_:didReceive:)"
path: /documentation/backgroundassets/badownloaderextension-qwaw/backgrounddownload(_:didreceive:)-7qfcp
url: https://developer.apple.com/documentation/backgroundassets/badownloaderextension-qwaw/backgrounddownload(_:didreceive:)-7qfcp
kind: method
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# backgroundDownload(_:didReceive:)

*Instance Method*

Handles an authentication challenge.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func backgroundDownload(_ download: BADownload, didReceive challenge: URLAuthenticationChallenge) async -> (URLSession.AuthChallengeDisposition, URLCredential?)
```

## Parameters

- `download`: The download for which the server presented the authentication challenge.
- `challenge`: The authentication challenge.

## Return Value

The disposition with which to respond to the authentication challenge and the credential, if any, to use while doing so.

## Discussion

If your app doesn’t use Apple hosting, then you can override this default implementation to provide your own handling for authentication challenges from your server.
