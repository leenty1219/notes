---
title: "webpageURL"
path: /documentation/safariservices/sfuniversallink/webpageurl
url: https://developer.apple.com/documentation/safariservices/sfuniversallink/webpageurl
kind: property
module: Safari Services
platforms: "macOS 10.15+"
---

# webpageURL

*Instance Property*

The URL specified when initializing the receiver.

**Availability:** macOS 10.15+

```swift
var webpageURL: URL { get }
```

## Discussion

This property returns the URL passed when initializing the receiver. This property is read-only.

## See Also

### Configuring Universal Links

- [`applicationURL`](applicationurl.md) — The URL to the app that can open this universal link.
- [`isEnabled`](isenabled.md) — A flag that indicates whether the universal link is enabled.
