---
title: "contentKeySpecifier"
path: /documentation/avfoundation/avcontentkeyrequest/contentkeyspecifier
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyrequest/contentkeyspecifier
kind: property
module: AVFoundation
platforms: "iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+"
---

# contentKeySpecifier

*Instance Property*

The requested content key specifier.

**Availability:** iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+

```swift
var contentKeySpecifier: AVContentKeySpecifier { get }
```

## See Also

### Inspecting a request

- [`contentKey`](contentkey.md) — The generated content key.
- [`options`](options.md) — A dictionary of options used to initialize key loading.
- [`AVContentKeyRequest.RetryReason`](retryreason.md) — The reason for asking the client to retry a content key request.
