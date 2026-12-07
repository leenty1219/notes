---
title: "requestWithURL:"
path: /documentation/foundation/nsurlrequest/requestwithurl:
url: https://developer.apple.com/documentation/foundation/nsurlrequest/requestwithurl:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# requestWithURL:

*Type Method*

Creates and returns a URL request for a specified URL.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) requestWithURL:(NSURL *) URL;
```

## Parameters

- `URL`: The URL for the new request.

## Return Value

The newly created URL request.

## Discussion

The request is created with the with the default cache policy ([`NSURLRequest.CachePolicy.useProtocolCachePolicy`](cachepolicy-swift.enum/useprotocolcachepolicy.md)), and the default timeout interval (60 seconds).

## See Also

### Creating requests

- [`init(url:)`](init(url_)-7dmpd~84dbd4.md) — Creates a URL request for a specified URL.
- [`requestWithURL:cachePolicy:timeoutInterval:`](requestwithurl_cachepolicy_timeoutinterval_~9b4b51.md) — Creates and returns an initialized URL request with specified URL, cache policy, and timeout values.
- [`init(url:cachePolicy:timeoutInterval:)`](init(url_cachepolicy_timeoutinterval_)-2giyj~00e326.md) — Creates a URL request with the specified URL, cache policy, and timeout values.
