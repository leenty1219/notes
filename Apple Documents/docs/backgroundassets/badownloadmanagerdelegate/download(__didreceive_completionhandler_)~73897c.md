---
title: "download(_:didReceive:completionHandler:)"
path: /documentation/backgroundassets/badownloadmanagerdelegate/download(_:didreceive:completionhandler:)
url: https://developer.apple.com/documentation/backgroundassets/badownloadmanagerdelegate/download(_:didreceive:completionhandler:)
kind: method
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# download(_:didReceive:completionHandler:)

*Instance Method*

Tells the delegate to resolve the specified URL authentication challenge.

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
optional func download(_ download: BADownload, didReceive challenge: URLAuthenticationChallenge, completionHandler: @escaping @Sendable (URLSession.AuthChallengeDisposition, URLCredential?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

```swift
optional func download(_ download: BADownload, didReceive challenge: URLAuthenticationChallenge) async -> (URLSession.AuthChallengeDisposition, URLCredential?)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

## Parameters

- `download`: The associated asset download.
- `challenge`: An object that provides the information you need to decide how to respond to the server’s request for authentication.
- `completionHandler`: The completion handler you call to tell the system how to respond to the challenge.

## Discussion

The completion handler takes the following parameters:

- An [`URLSession.AuthChallengeDisposition`](../../foundation/urlsession/authchallengedisposition.md) that indicates whether the system processes, cancels, or rejects the challenge.
- If the specified dispostion is [`URLSession.AuthChallengeDisposition.useCredential`](../../foundation/urlsession/authchallengedisposition/usecredential.md), the [`URLCredential`](../../foundation/urlcredential.md) to use for authentication; otherwise, specify `nil`.

If you implement this method, make sure to call the completion handler promptly and with the necessary information. Otherwise, the server may deny the request and the associated asset download fails.

For more information about authentication challenges, see [Handling an authentication challenge](../../foundation/handling-an-authentication-challenge.md).

## See Also

### Reacting to download events

- [`downloadDidBegin(_:)`](downloaddidbegin(__)~0962e3.md) — Informs the delegate about a started asset download.
- [`download(_:didWriteBytes:totalBytesWritten:totalBytesExpectedToWrite:)`](download(__didwritebytes_totalbyteswritten_totalbytesexpectedtowrite_)~ace1a4.md) — Informs the delegate about the progress of the specified asset download.
- [`downloadDidPause(_:)`](downloaddidpause(__)~1d775b.md) — Informs the delegate about a paused asset download.
