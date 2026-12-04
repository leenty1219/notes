---
title: "options"
path: /documentation/avfoundation/avcontentkeyrequest/options
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyrequest/options
kind: property
module: AVFoundation
platforms: "iOS 12.2+, iPadOS 12.2+, Mac Catalyst 13.1+, macOS 10.14.4+, tvOS 12.2+, visionOS 1.0+, watchOS 7.0+"
---

# options

*Instance Property*

A dictionary of options used to initialize key loading.

**Availability:** iOS 12.2+, iPadOS 12.2+, Mac Catalyst 13.1+, macOS 10.14.4+, tvOS 12.2+, visionOS 1.0+, watchOS 7.0+

```swift
var options: [String : any Sendable] { get }
```

## See Also

### Inspecting a request

- [`contentKey`](contentkey.md) — The generated content key.
- [`contentKeySpecifier`](contentkeyspecifier.md) — The requested content key specifier.
- [`AVContentKeyRequest.RetryReason`](retryreason.md) — The reason for asking the client to retry a content key request.
