---
title: "init(url:)"
path: /documentation/authenticationservices/asautofillurlscope/init(url:)
url: https://developer.apple.com/documentation/authenticationservices/asautofillurlscope/init(url:)
kind: init
module: Authentication Services
platforms: "iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, macOS 26.2+, visionOS 26.2+"
---

# init(url:)

*Initializer*

Initialize with the components of a URL.

**Availability:** iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, macOS 26.2+, visionOS 26.2+

```swift
init?(url: URL)
```

## Parameters

- `url`: The URL to expand.

## Discussion

If the url string from the URL is malformed, nil is returned.
