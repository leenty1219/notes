---
title: "backgroundDownload(_:didReceive:)"
path: /documentation/backgroundassets/badownloaderextension-qwaw/backgrounddownload(_:didreceive:)
url: https://developer.apple.com/documentation/backgroundassets/badownloaderextension-qwaw/backgrounddownload(_:didreceive:)
kind: method
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# backgroundDownload(_:didReceive:)

*Instance Method*

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
func backgroundDownload(_ download: BADownload, didReceive challenge: URLAuthenticationChallenge) async -> (URLSession.AuthChallengeDisposition, URLCredential?)
```

## Default Implementations

### BADownloaderExtension Implementations

- [`backgroundDownload(_:didReceive:)`](backgrounddownload(__didreceive_)-5vjx7~49c95f.md) — Download is about to begin but requires an authentication challenge to continue.
- [`backgroundDownload(_:didReceive:)`](backgrounddownload(__didreceive_)-7qfcp~c8147e.md) — Handles an authentication challenge.

## See Also

### Processing downloads

- [`backgroundDownload(_:finishedWithFileURL:)`](backgrounddownload(__finishedwithfileurl_)~000089.md)
- [`backgroundDownload(_:failedWithError:)`](backgrounddownload(__failedwitherror_)~0e1c64.md)
