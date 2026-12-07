---
title: "requiresDNSSECValidation"
path: /documentation/foundation/nsmutableurlrequest/requiresdnssecvalidation
url: https://developer.apple.com/documentation/foundation/nsmutableurlrequest/requiresdnssecvalidation
kind: property
module: Foundation
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 16.1+, visionOS 1.0+, watchOS 9.1+"
---

# requiresDNSSECValidation

*Instance Property*

A Boolean value that indicates whether a request requires DNSSEC validation during DNS lookup.

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 16.1+, visionOS 1.0+, watchOS 9.1+

```swift
var requiresDNSSECValidation: Bool { get set }
```

## Discussion

`YES` if the DNS lookup for this request should require DNSSEC validation. Defaults to `NO`.
