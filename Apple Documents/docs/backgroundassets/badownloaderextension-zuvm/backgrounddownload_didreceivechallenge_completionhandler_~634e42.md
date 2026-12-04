---
title: "backgroundDownload:didReceiveChallenge:completionHandler:"
path: /documentation/backgroundassets/badownloaderextension-zuvm/backgrounddownload:didreceivechallenge:completionhandler:
url: https://developer.apple.com/documentation/backgroundassets/badownloaderextension-zuvm/backgrounddownload:didreceivechallenge:completionhandler:
kind: method
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# backgroundDownload:didReceiveChallenge:completionHandler:

*Instance Method*

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```occ
- (void) backgroundDownload:(BADownload *) download didReceiveChallenge:(NSURLAuthenticationChallenge *) challenge completionHandler:(void (^)(NSURLSessionAuthChallengeDisposition disposition, NSURLCredential *credential)) completionHandler;
```

## See Also

### Processing downloads

- [`backgroundDownload:finishedWithFileURL:`](backgrounddownload_finishedwithfileurl_~e6894d.md)
- [`backgroundDownload:failedWithError:`](backgrounddownload_failedwitherror_~64fe9e.md)
