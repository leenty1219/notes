---
title: "storageURL"
path: /documentation/avfoundation/avcontentkeysession/storageurl
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysession/storageurl
kind: property
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# storageURL

*Instance Property*

A URL that points to a writable storage directory.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
var storageURL: URL? { get }
```

## Discussion

The writable directory stores expired session reports.

## See Also

### Inspecting the session

- [`keySystem`](keysystem.md) — The type of key system used to retrieve keys.
- [`AVContentKeySystem`](../avcontentkeysystem.md) — A key-delivery method for a content key session.
