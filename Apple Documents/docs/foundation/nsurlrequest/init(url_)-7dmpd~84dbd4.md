---
title: "init(url:)"
path: /documentation/foundation/nsurlrequest/init(url:)-7dmpd
url: https://developer.apple.com/documentation/foundation/nsurlrequest/init(url:)-7dmpd
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(url:)

*Initializer*

Creates a URL request for a specified URL.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(url URL: URL)
```

## Parameters

- `URL`: The URL for the request.

## Return Value

The initialized URL request.

## Discussion

The request is created with the with the default cache policy ([`NSURLRequest.CachePolicy.useProtocolCachePolicy`](cachepolicy-swift.enum/useprotocolcachepolicy.md)), and the default timeout interval (60 seconds).

## See Also

### Creating requests

- [`init(url:cachePolicy:timeoutInterval:)`](init(url_cachepolicy_timeoutinterval_)-2giyj~00e326.md) — Creates a URL request with the specified URL, cache policy, and timeout values.
