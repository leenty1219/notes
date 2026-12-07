---
title: "url"
path: /documentation/foundation/urlcomponents/url
url: https://developer.apple.com/documentation/foundation/urlcomponents/url
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# url

*Instance Property*

A URL created from the components.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var url: URL? { get }
```

## Discussion

If the NSURLComponents has an authority component (user, password, host or port) and a path component, then the path must either begin with “/” or be an empty string. If the NSURLComponents does not have an authority component (user, password, host or port) and has a path component, the path component must not start with “//”. If those requirements are not met, nil is returned.

## See Also

### Getting the URL

- [`url(relativeTo:)`](url(relativeto_)~f2f3b8.md) — Returns a URL based on the component settings and relative to a given base URL.
- [`string`](string.md) — A URL derived from the components object, in string form.
