---
title: "init(url:cachePolicy:timeoutInterval:)"
path: /documentation/foundation/nsurlrequest/init(url:cachepolicy:timeoutinterval:)-2giyj
url: https://developer.apple.com/documentation/foundation/nsurlrequest/init(url:cachepolicy:timeoutinterval:)-2giyj
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(url:cachePolicy:timeoutInterval:)

*Initializer*

Creates a URL request with the specified URL, cache policy, and timeout values.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(url URL: URL, cachePolicy: NSURLRequest.CachePolicy, timeoutInterval: TimeInterval)
```

## Parameters

- `URL`: The URL for the request.
- `cachePolicy`: The cache policy for the request.
- `timeoutInterval`: The timeout interval for the request, in seconds.

## Return Value

The initialized URL request.

## Discussion

This is the designated initializer for `NSURLRequest`.

## See Also

### Creating requests

- [`init(url:)`](init(url_)-7dmpd~84dbd4.md) — Creates a URL request for a specified URL.
