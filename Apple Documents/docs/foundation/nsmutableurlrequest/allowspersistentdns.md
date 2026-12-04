---
title: "allowsPersistentDNS"
path: /documentation/foundation/nsmutableurlrequest/allowspersistentdns
url: https://developer.apple.com/documentation/foundation/nsmutableurlrequest/allowspersistentdns
kind: property
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# allowsPersistentDNS

*Instance Property*

A Boolean value that indicates whether storing and usage of DNS answers in a persistent per-process cache is allowed.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var allowsPersistentDNS: Bool { get set }
```

## Discussion

This should only be set for hostnames whose resolutions are not expected to change across networks. Defaults to `NO`.
