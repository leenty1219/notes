---
title: "contentKey"
path: /documentation/avfoundation/avcontentkeyrequest/contentkey
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyrequest/contentkey
kind: property
module: AVFoundation
platforms: "iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+"
---

# contentKey

*Instance Property*

The generated content key.

**Availability:** iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+

```swift
var contentKey: AVContentKey? { get }
```

## See Also

### Inspecting a request

- [`contentKeySpecifier`](contentkeyspecifier.md) — The requested content key specifier.
- [`options`](options.md) — A dictionary of options used to initialize key loading.
- [`AVContentKeyRequest.RetryReason`](retryreason.md) — The reason for asking the client to retry a content key request.
