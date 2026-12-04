---
title: "requestWithURL:cachePolicy:timeoutInterval:"
path: /documentation/foundation/nsurlrequest/requestwithurl:cachepolicy:timeoutinterval:
url: https://developer.apple.com/documentation/foundation/nsurlrequest/requestwithurl:cachepolicy:timeoutinterval:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# requestWithURL:cachePolicy:timeoutInterval:

*Type Method*

Creates and returns an initialized URL request with specified URL, cache policy, and timeout values.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) requestWithURL:(NSURL *) URL cachePolicy:(NSURLRequestCachePolicy) cachePolicy timeoutInterval:(NSTimeInterval) timeoutInterval;
```

## Parameters

- `URL`: The URL for the new request.
- `cachePolicy`: The cache policy for the new request.
- `timeoutInterval`: The timeout interval for the new request, in seconds.

## Return Value

The initialized URL request.

## See Also

### Creating requests

- [`requestWithURL:`](requestwithurl_~1dd2c9.md) — Creates and returns a URL request for a specified URL.
- [`init(url:)`](init(url_)-7dmpd~84dbd4.md) — Creates a URL request for a specified URL.
- [`init(url:cachePolicy:timeoutInterval:)`](init(url_cachepolicy_timeoutinterval_)-2giyj~00e326.md) — Creates a URL request with the specified URL, cache policy, and timeout values.
