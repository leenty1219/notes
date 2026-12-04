---
title: "page(_:willNavigateTo:)"
path: /documentation/safariservices/sfsafariextensionhandling/page(_:willnavigateto:)
url: https://developer.apple.com/documentation/safariservices/sfsafariextensionhandling/page(_:willnavigateto:)
kind: method
module: Safari Services
platforms: "macOS 10.15+"
---

# page(_:willNavigateTo:)

*Instance Method*

A method the system calls when a webpage is about to navigate to a new URL.

**Availability:** macOS 10.15+

```swift
optional func page(_ page: SFSafariPage, willNavigateTo url: URL?)
```

## Parameters

- `page`: The webpage from which the user or script initiated the navigation.
- `url`: A URL for the destination webpage.

## Discussion

The `url` parameter is `nil` if the extension does not have permission to access the destination webpage.
